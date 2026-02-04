//! RabbitMQ 健康检查

use crate::client::RabbitMQClient;
use errors::AppResult;
use tracing::debug;

/// 健康检查结果
#[derive(Debug, Clone)]
pub struct HealthCheckResult {
    pub healthy: bool,
    pub message: String,
}

impl RabbitMQClient {
    /// 执行健康检查
    pub async fn health_check(&self) -> AppResult<HealthCheckResult> {
        debug!("Performing RabbitMQ health check");

        let status = self.connection().status();

        if status.connected() {
            Ok(HealthCheckResult {
                healthy: true,
                message: "RabbitMQ connection is healthy".to_string(),
            })
        } else {
            Ok(HealthCheckResult {
                healthy: false,
                message: format!("RabbitMQ connection status: {:?}", status.state()),
            })
        }
    }
}

/// 检查 RabbitMQ 连接状态
pub async fn check_connection(client: &RabbitMQClient) -> bool {
    match client.health_check().await {
        Ok(result) => result.healthy,
        Err(_) => false,
    }
}
