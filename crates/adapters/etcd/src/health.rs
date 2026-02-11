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

        // 尝试执行一个简单的操作来验证连接
        // 使用 get 操作，即使键不存在也能验证连接是否正常
        match self.get("__health_check_probe__").await {
            Ok(_) => {
                // get 成功（无论键是否存在）说明连接正常
                Ok(HealthCheckResult {
                    healthy: true,
                    message: "Etcd connection successful".to_string(),
                })
            }
            Err(e) => {
                // get 失败说明连接有问题
                Ok(HealthCheckResult {
                    healthy: false,
                    message: format!("Etcd connection failed: {}", e),
                })
            }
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
