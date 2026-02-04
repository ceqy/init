use async_trait::async_trait;
use std::sync::Arc;
use tracing::debug;

use crate::domain::services::storage::StorageService;
use adapter_minio::MinioClient;
use errors::AppResult;

/// MinIO 存储服务实现
pub struct MinioStorageService {
    client: Arc<MinioClient>,
}

impl MinioStorageService {
    /// 创建新的 MinIO 存储服务
    pub fn new(client: Arc<MinioClient>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl StorageService for MinioStorageService {
    async fn upload(&self, key: &str, data: Vec<u8>, content_type: &str) -> AppResult<()> {
        debug!("Uploading file to MinIO: {}", key);
        self.client.put_object(key, &data, Some(content_type)).await
    }

    async fn presigned_put_url(&self, key: &str, expires_secs: u64) -> AppResult<String> {
        debug!("Generating presigned PUT URL for: {}", key);
        self.client
            .presigned_put_url(key, std::time::Duration::from_secs(expires_secs))
            .await
    }

    async fn presigned_get_url(&self, key: &str, expires_secs: u64) -> AppResult<String> {
        debug!("Generating presigned GET URL for: {}", key);
        self.client
            .presigned_get_url(key, std::time::Duration::from_secs(expires_secs))
            .await
    }

    async fn delete(&self, key: &str) -> AppResult<()> {
        debug!("Deleting file from MinIO: {}", key);
        self.client.delete_object(key).await
    }
}
