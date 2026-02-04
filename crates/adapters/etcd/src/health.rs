//! Etcd 健康检查

use crate::client::EtcdClient;
use errors::AppResult;
use tracing::debug;

/// 健康检查结果
#[derive(Debug, Clone)]
pub struct HealthCheckResult {
    pub healthy: bool,
    pub message: String,
}

impl EtcdClient {
    /// 执行健康检查
    pub async fn health_check(&mut self) -> AppResult<HealthCheckResult> {
        debug!("Performing Etcd health check");

        // 尝试获取一个不存在的键来验证连接
        match self.get("__health_check__").await {
            Ok(_) => Ok(HealthCheckResult {
                healthy: true,
                message: "Etcd connection successful".to_string(),
            }),
            Err(e) => Ok(HealthCheckResult {
                healthy: false,
                message: format!("Etcd connection failed: {}", e),
            }),
        }
    }
}

/// 检查 Etcd 连接状态
pub async fn check_connection(client: &mut EtcdClient) -> bool {
    match client.health_check().await {
        Ok(result) => result.healthy,
        Err(_) => false,
    }
}
