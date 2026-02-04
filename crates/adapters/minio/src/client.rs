//! MinIO 客户端

use crate::config::MinioConfig;
use crate::multipart::{MultipartConfig, MultipartUpload, MultipartUploadBuilder};
use crate::retry::{RetryConfig, RetryExecutor};
use bytes::Bytes;
use errors::{AppError, AppResult};
use s3::Region;
use s3::bucket::Bucket;
use s3::creds::Credentials;
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, info};

/// 对象元信息
#[derive(Debug, Clone)]
pub struct ObjectInfo {
    /// 对象键
    pub key: String,
    /// 内容类型
    pub content_type: Option<String>,
    /// 内容长度（字节）
    pub content_length: u64,
    /// ETag
    pub etag: Option<String>,
    /// 最后修改时间
    pub last_modified: Option<String>,
}

/// MinIO 客户端
pub struct MinioClient {
    bucket: Arc<Bucket>,
    config: MinioConfig,
    retry_config: RetryConfig,
}

impl MinioClient {
    /// 创建新的 MinIO 客户端
    pub async fn new(config: MinioConfig, bucket_name: &str) -> AppResult<Self> {
        let region = Region::Custom {
            region: config.region.clone(),
            endpoint: config.endpoint.clone(),
        };

        let credentials = Credentials::new(
            Some(&config.access_key),
            Some(&config.secret_key),
            None,
            None,
            None,
        )
        .map_err(|e| AppError::internal(format!("Failed to create credentials: {}", e)))?;

        let bucket = Bucket::new(bucket_name, region, credentials)
            .map_err(|e| AppError::internal(format!("Failed to create bucket: {}", e)))?
            .with_path_style();

        info!("MinIO client created for bucket: {}", bucket_name);

        Ok(Self {
            bucket: Arc::new(*bucket),
            config,
            retry_config: RetryConfig::default(),
        })
    }

    /// 设置重试配置
    pub fn with_retry_config(mut self, config: RetryConfig) -> Self {
        self.retry_config = config;
        self
    }

    /// 获取内部 bucket 引用（用于分片上传）
    pub fn bucket(&self) -> Arc<Bucket> {
        self.bucket.clone()
    }

    /// 上传对象
    pub async fn put_object(
        &self,
        key: &str,
        data: &[u8],
        content_type: Option<&str>,
    ) -> AppResult<()> {
        debug!("Uploading object: {}", key);

        let ct = content_type.unwrap_or("application/octet-stream");

        self.bucket
            .put_object_with_content_type(key, data, ct)
            .await
            .map_err(|e| AppError::internal(format!("Failed to upload object: {}", e)))?;

        debug!("Object uploaded successfully: {}", key);
        Ok(())
    }

    /// 上传对象（带重试）
    pub async fn put_object_with_retry(
        &self,
        key: &str,
        data: &[u8],
        content_type: Option<&str>,
    ) -> AppResult<()> {
        let executor = RetryExecutor::new(self.retry_config.clone());
        let bucket = self.bucket.clone();
        let key = key.to_string();
        let data = data.to_vec();
        let ct = content_type.map(|s| s.to_string());

        executor
            .execute(|| {
                let bucket = bucket.clone();
                let key = key.clone();
                let data = data.clone();
                let ct = ct.clone();
                async move {
                    let content_type = ct.as_deref().unwrap_or("application/octet-stream");
                    bucket
                        .put_object_with_content_type(&key, &data, content_type)
                        .await
                        .map_err(|e| AppError::internal(format!("Failed to upload object: {}", e)))?;
                    Ok(())
                }
            })
            .await
    }

    /// 下载对象
    pub async fn get_object(&self, key: &str) -> AppResult<Bytes> {
        debug!("Downloading object: {}", key);

        let response = self
            .bucket
            .get_object(key)
            .await
            .map_err(|e| AppError::not_found(format!("Object not found: {}", e)))?;

        debug!("Object downloaded successfully: {}", key);
        Ok(Bytes::from(response.to_vec()))
    }

    /// 下载对象（带重试）
    pub async fn get_object_with_retry(&self, key: &str) -> AppResult<Bytes> {
        let executor = RetryExecutor::new(self.retry_config.clone());
        let bucket = self.bucket.clone();
        let key = key.to_string();

        executor
            .execute(|| {
                let bucket = bucket.clone();
                let key = key.clone();
                async move {
                    let response = bucket
                        .get_object(&key)
                        .await
                        .map_err(|e| AppError::not_found(format!("Object not found: {}", e)))?;
                    Ok(Bytes::from(response.to_vec()))
                }
            })
            .await
    }

    /// 删除对象
    pub async fn delete_object(&self, key: &str) -> AppResult<()> {
        debug!("Deleting object: {}", key);

        self.bucket
            .delete_object(key)
            .await
            .map_err(|e| AppError::internal(format!("Failed to delete object: {}", e)))?;

        debug!("Object deleted successfully: {}", key);
        Ok(())
    }

    /// 检查对象是否存在
    pub async fn object_exists(&self, key: &str) -> AppResult<bool> {
        match self.bucket.head_object(key).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// 获取对象元信息
    pub async fn get_object_info(&self, key: &str) -> AppResult<ObjectInfo> {
        debug!("Getting object info: {}", key);

        let (head, status) = self
            .bucket
            .head_object(key)
            .await
            .map_err(|e| AppError::not_found(format!("Object not found: {}", e)))?;

        if status != 200 {
            return Err(AppError::not_found(format!(
                "Object not found, status: {}",
                status
            )));
        }

        Ok(ObjectInfo {
            key: key.to_string(),
            content_type: head.content_type,
            content_length: head.content_length.unwrap_or(0) as u64,
            etag: head.e_tag,
            last_modified: head.last_modified,
        })
    }

    /// 复制对象
    pub async fn copy_object(&self, source_key: &str, dest_key: &str) -> AppResult<()> {
        debug!("Copying object from {} to {}", source_key, dest_key);

        // 构建源路径：/bucket/key
        let source_path = format!("/{}/{}", self.bucket.name(), source_key);

        self.bucket
            .copy_object_internal(&source_path, dest_key)
            .await
            .map_err(|e| AppError::internal(format!("Failed to copy object: {}", e)))?;

        debug!("Object copied successfully: {} -> {}", source_key, dest_key);
        Ok(())
    }

    /// 跨 bucket 复制对象
    pub async fn copy_object_to_bucket(
        &self,
        source_key: &str,
        dest_bucket: &str,
        dest_key: &str,
    ) -> AppResult<()> {
        debug!(
            "Copying object from {}:{} to {}:{}",
            self.bucket.name(),
            source_key,
            dest_bucket,
            dest_key
        );

        // 构建源路径
        let source_path = format!("/{}/{}", self.bucket.name(), source_key);

        // 创建目标 bucket 客户端
        let dest_config = self.config.clone();
        let dest_client = MinioClient::new(dest_config, dest_bucket).await?;

        dest_client
            .bucket
            .copy_object_internal(&source_path, dest_key)
            .await
            .map_err(|e| AppError::internal(format!("Failed to copy object: {}", e)))?;

        debug!(
            "Object copied successfully: {}:{} -> {}:{}",
            self.bucket.name(),
            source_key,
            dest_bucket,
            dest_key
        );
        Ok(())
    }

    /// 生成预签名下载 URL
    pub async fn presigned_get_url(&self, key: &str, expires: Duration) -> AppResult<String> {
        let url = self
            .bucket
            .presign_get(key, expires.as_secs() as u32, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to generate presigned URL: {}", e)))?;

        Ok(url)
    }

    /// 生成预签名上传 URL
    pub async fn presigned_put_url(&self, key: &str, expires: Duration) -> AppResult<String> {
        let url = self
            .bucket
            .presign_put(key, expires.as_secs() as u32, None, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to generate presigned URL: {}", e)))?;

        Ok(url)
    }

    /// 列出对象
    pub async fn list_objects(&self, prefix: Option<&str>) -> AppResult<Vec<String>> {
        let prefix_str = prefix.unwrap_or("");

        let results = self
            .bucket
            .list(prefix_str.to_string(), None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to list objects: {}", e)))?;

        let keys: Vec<String> = results
            .iter()
            .flat_map(|r| r.contents.iter().map(|o| o.key.clone()))
            .collect();

        Ok(keys)
    }

    /// 列出对象（带详细信息）
    pub async fn list_objects_with_info(&self, prefix: Option<&str>) -> AppResult<Vec<ObjectInfo>> {
        let prefix_str = prefix.unwrap_or("");

        let results = self
            .bucket
            .list(prefix_str.to_string(), None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to list objects: {}", e)))?;

        let objects: Vec<ObjectInfo> = results
            .iter()
            .flat_map(|r| {
                r.contents.iter().map(|o| ObjectInfo {
                    key: o.key.clone(),
                    content_type: None,
                    content_length: o.size,
                    etag: o.e_tag.clone(),
                    last_modified: Some(o.last_modified.clone()),
                })
            })
            .collect();

        Ok(objects)
    }

    /// 创建分片上传构建器
    pub fn multipart_upload(&self, key: impl Into<String>) -> MultipartUploadBuilder {
        MultipartUploadBuilder::new(self.bucket.clone(), key)
    }

    /// 初始化分片上传
    pub async fn initiate_multipart_upload(
        &self,
        key: &str,
        content_type: Option<&str>,
    ) -> AppResult<MultipartUpload> {
        MultipartUpload::initiate(
            self.bucket.clone(),
            key,
            content_type,
            MultipartConfig::default(),
        )
        .await
    }

    /// 获取配置
    pub fn config(&self) -> &MinioConfig {
        &self.config
    }
}
