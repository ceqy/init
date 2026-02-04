//! MinIO 客户端

use crate::config::MinioConfig;
use bytes::Bytes;
use errors::{AppError, AppResult};
use s3::Region;
use s3::bucket::Bucket;
use s3::creds::Credentials;
use std::time::Duration;
use tracing::{debug, info};

/// MinIO 客户端
pub struct MinioClient {
    bucket: Bucket,
    config: MinioConfig,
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
            bucket: *bucket,
            config,
        })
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

    /// 获取配置
    pub fn config(&self) -> &MinioConfig {
        &self.config
    }
}
