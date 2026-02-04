//! 分片上传模块
//!
//! 支持大文件的分片上传，包括：
//! - 初始化分片上传
//! - 上传分片
//! - 完成/中止分片上传

use bytes::Bytes;
use errors::{AppError, AppResult};
use s3::bucket::Bucket;
use std::sync::Arc;
use tracing::{debug, info, warn};

/// 默认分片大小：5MB (MinIO/S3 最小分片大小)
pub const DEFAULT_PART_SIZE: usize = 5 * 1024 * 1024;

/// 最大分片大小：5GB
pub const MAX_PART_SIZE: usize = 5 * 1024 * 1024 * 1024;

/// 最大分片数量
pub const MAX_PARTS: usize = 10000;

/// 分片上传配置
#[derive(Debug, Clone)]
pub struct MultipartConfig {
    /// 分片大小（字节）
    pub part_size: usize,
    /// 并发上传数量
    pub concurrency: usize,
}

impl Default for MultipartConfig {
    fn default() -> Self {
        Self {
            part_size: DEFAULT_PART_SIZE,
            concurrency: 4,
        }
    }
}

impl MultipartConfig {
    /// 创建新的分片配置
    pub fn new(part_size: usize) -> Self {
        Self {
            part_size: part_size.max(DEFAULT_PART_SIZE).min(MAX_PART_SIZE),
            ..Default::default()
        }
    }

    /// 设置并发数
    pub fn with_concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency.max(1);
        self
    }
}

/// 已上传的分片信息
#[derive(Debug, Clone)]
pub struct UploadedPart {
    /// 分片编号 (1-10000)
    pub part_number: u32,
    /// ETag
    pub etag: String,
}

/// 分片上传会话
pub struct MultipartUpload {
    bucket: Arc<Bucket>,
    key: String,
    upload_id: String,
    parts: Vec<UploadedPart>,
    config: MultipartConfig,
}

impl MultipartUpload {
    /// 初始化分片上传
    pub async fn initiate(
        bucket: Arc<Bucket>,
        key: &str,
        content_type: Option<&str>,
        config: MultipartConfig,
    ) -> AppResult<Self> {
        let ct = content_type.unwrap_or("application/octet-stream");

        debug!("Initiating multipart upload for key: {}", key);

        let response = bucket
            .initiate_multipart_upload(key, ct)
            .await
            .map_err(|e| AppError::internal(format!("Failed to initiate multipart upload: {}", e)))?;

        info!(
            key = key,
            upload_id = response.upload_id,
            "Multipart upload initiated"
        );

        Ok(Self {
            bucket,
            key: key.to_string(),
            upload_id: response.upload_id,
            parts: Vec::new(),
            config,
        })
    }

    /// 上传单个分片
    pub async fn upload_part(&mut self, part_number: u32, data: &[u8]) -> AppResult<UploadedPart> {
        if part_number < 1 || part_number > MAX_PARTS as u32 {
            return Err(AppError::validation(format!(
                "Part number must be between 1 and {}",
                MAX_PARTS
            )));
        }

        debug!(
            key = self.key,
            part_number = part_number,
            size = data.len(),
            "Uploading part"
        );

        let response = self
            .bucket
            .put_multipart_chunk(
                data.to_vec(),
                &self.key,
                part_number,
                &self.upload_id,
                "application/octet-stream",
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to upload part {}: {}", part_number, e)))?;

        // rust-s3 的 Part 结构体包含 etag 字段
        let etag = response.etag.clone();

        let part = UploadedPart {
            part_number,
            etag,
        };

        self.parts.push(part.clone());

        debug!(
            key = self.key,
            part_number = part_number,
            etag = part.etag,
            "Part uploaded successfully"
        );

        Ok(part)
    }

    /// 完成分片上传
    pub async fn complete(self) -> AppResult<String> {
        if self.parts.is_empty() {
            return Err(AppError::validation("No parts uploaded"));
        }

        debug!(
            key = self.key,
            parts_count = self.parts.len(),
            "Completing multipart upload"
        );

        // 按分片编号排序
        let mut parts = self.parts;
        parts.sort_by_key(|p| p.part_number);

        // 构建完成请求的分片列表
        let part_list: Vec<s3::serde_types::Part> = parts
            .iter()
            .map(|p| s3::serde_types::Part {
                part_number: p.part_number,
                etag: p.etag.clone(),
            })
            .collect();

        let response = self
            .bucket
            .complete_multipart_upload(&self.key, &self.upload_id, part_list)
            .await
            .map_err(|e| AppError::internal(format!("Failed to complete multipart upload: {}", e)))?;

        // 从响应头中获取 ETag
        let headers = response.headers();
        let etag = headers
            .get("etag")
            .map(|s| s.trim_matches('"').to_string())
            .unwrap_or_default();

        info!(
            key = self.key,
            etag = etag,
            "Multipart upload completed"
        );

        Ok(etag)
    }

    /// 中止分片上传
    pub async fn abort(self) -> AppResult<()> {
        warn!(
            key = self.key,
            upload_id = self.upload_id,
            "Aborting multipart upload"
        );

        self.bucket
            .abort_upload(&self.key, &self.upload_id)
            .await
            .map_err(|e| AppError::internal(format!("Failed to abort multipart upload: {}", e)))?;

        info!(key = self.key, "Multipart upload aborted");

        Ok(())
    }

    /// 获取上传 ID
    pub fn upload_id(&self) -> &str {
        &self.upload_id
    }

    /// 获取已上传的分片列表
    pub fn uploaded_parts(&self) -> &[UploadedPart] {
        &self.parts
    }

    /// 获取配置
    pub fn config(&self) -> &MultipartConfig {
        &self.config
    }
}

/// 分片上传辅助函数：将数据分割成分片
pub fn split_into_parts(data: &[u8], part_size: usize) -> Vec<(u32, &[u8])> {
    let part_size = part_size.max(DEFAULT_PART_SIZE);
    let mut parts = Vec::new();
    let mut offset = 0;
    let mut part_number = 1u32;

    while offset < data.len() {
        let end = (offset + part_size).min(data.len());
        parts.push((part_number, &data[offset..end]));
        offset = end;
        part_number += 1;
    }

    parts
}

/// 计算给定数据大小需要的分片数量
pub fn calculate_parts_count(data_size: usize, part_size: usize) -> usize {
    let part_size = part_size.max(DEFAULT_PART_SIZE);
    (data_size + part_size - 1) / part_size
}

/// 分片上传构建器
pub struct MultipartUploadBuilder {
    bucket: Arc<Bucket>,
    key: String,
    content_type: Option<String>,
    config: MultipartConfig,
}

impl MultipartUploadBuilder {
    /// 创建新的构建器
    pub fn new(bucket: Arc<Bucket>, key: impl Into<String>) -> Self {
        Self {
            bucket,
            key: key.into(),
            content_type: None,
            config: MultipartConfig::default(),
        }
    }

    /// 设置内容类型
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    /// 设置分片大小
    pub fn part_size(mut self, size: usize) -> Self {
        self.config.part_size = size.max(DEFAULT_PART_SIZE).min(MAX_PART_SIZE);
        self
    }

    /// 设置并发数
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.config.concurrency = concurrency.max(1);
        self
    }

    /// 初始化上传
    pub async fn initiate(self) -> AppResult<MultipartUpload> {
        MultipartUpload::initiate(
            self.bucket,
            &self.key,
            self.content_type.as_deref(),
            self.config,
        )
        .await
    }

    /// 一次性上传所有数据（自动分片）
    pub async fn upload_all(self, data: Bytes) -> AppResult<String> {
        let mut upload = self.initiate().await?;
        let part_size = upload.config().part_size;

        let parts = split_into_parts(&data, part_size);

        for (part_number, part_data) in parts {
            upload.upload_part(part_number, part_data).await?;
        }

        upload.complete().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_into_parts() {
        let data = vec![0u8; 12 * 1024 * 1024]; // 12MB
        let parts = split_into_parts(&data, DEFAULT_PART_SIZE);

        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].0, 1);
        assert_eq!(parts[0].1.len(), DEFAULT_PART_SIZE);
        assert_eq!(parts[1].0, 2);
        assert_eq!(parts[1].1.len(), DEFAULT_PART_SIZE);
        assert_eq!(parts[2].0, 3);
        assert_eq!(parts[2].1.len(), 2 * 1024 * 1024);
    }

    #[test]
    fn test_calculate_parts_count() {
        assert_eq!(calculate_parts_count(0, DEFAULT_PART_SIZE), 0);
        assert_eq!(calculate_parts_count(1, DEFAULT_PART_SIZE), 1);
        assert_eq!(calculate_parts_count(DEFAULT_PART_SIZE, DEFAULT_PART_SIZE), 1);
        assert_eq!(calculate_parts_count(DEFAULT_PART_SIZE + 1, DEFAULT_PART_SIZE), 2);
        assert_eq!(calculate_parts_count(DEFAULT_PART_SIZE * 3, DEFAULT_PART_SIZE), 3);
    }

    #[test]
    fn test_multipart_config_defaults() {
        let config = MultipartConfig::default();
        assert_eq!(config.part_size, DEFAULT_PART_SIZE);
        assert_eq!(config.concurrency, 4);
    }

    #[test]
    fn test_multipart_config_bounds() {
        // 小于最小值应该被调整
        let config = MultipartConfig::new(1024);
        assert_eq!(config.part_size, DEFAULT_PART_SIZE);

        // 大于最大值应该被调整
        let config = MultipartConfig::new(MAX_PART_SIZE + 1);
        assert_eq!(config.part_size, MAX_PART_SIZE);
    }
}
