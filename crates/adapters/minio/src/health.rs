//! MinIO 健康检查

use crate::client::MinioClient;
use errors::AppResult;
use tracing::debug;

/// 健康检查结果
#[derive(Debug, Clone)]
pub struct HealthCheckResult {
    pub healthy: bool,
    pub message: String,
}

impl MinioClient {
    /// 执行健康检查
    pub async fn health_check(&self) -> AppResult<HealthCheckResult> {
        debug!("Performing MinIO health check");

        // 尝试列出 bucket 中的对象（最多1个）来验证连接
        match self.list_objects(None).await {
            Ok(_) => Ok(HealthCheckResult {
                healthy: true,
                message: "MinIO connection successful".to_string(),
            }),
            Err(e) => Ok(HealthCheckResult {
                healthy: false,
                message: format!("MinIO connection failed: {}", e),
            }),
        }
    }
}

/// 检查 MinIO 连接状态
pub async fn check_connection(client: &MinioClient) -> bool {
    match client.health_check().await {
        Ok(result) => result.healthy,
        Err(_) => false,
    }
}
