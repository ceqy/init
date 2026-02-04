//! Email 健康检查

use crate::client::EmailClient;
use errors::AppResult;
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Email 健康检查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailHealthStatus {
    /// SMTP 服务器是否可达
    pub accessible: bool,
    /// SMTP 主机
    pub smtp_host: String,
    /// SMTP 端口
    pub smtp_port: u16,
    /// 响应时间（毫秒）
    pub response_time_ms: Option<u64>,
    /// 错误信息
    pub error: Option<String>,
}

impl EmailHealthStatus {
    /// 创建健康状态
    pub fn healthy(smtp_host: String, smtp_port: u16, response_time_ms: u64) -> Self {
        Self {
            accessible: true,
            smtp_host,
            smtp_port,
            response_time_ms: Some(response_time_ms),
            error: None,
        }
    }

    /// 创建不健康状态
    pub fn unhealthy(smtp_host: String, smtp_port: u16, error: String) -> Self {
        Self {
            accessible: false,
            smtp_host,
            smtp_port,
            response_time_ms: None,
            error: Some(error),
        }
    }

    /// 检查是否健康
    pub fn is_healthy(&self) -> bool {
        self.accessible && self.error.is_none()
    }
}

impl EmailClient {
    /// 执行健康检查
    ///
    /// 通过尝试建立 SMTP 连接来验证服务可用性
    pub async fn health_check(&self) -> AppResult<EmailHealthStatus> {
        debug!("Performing Email health check");

        let start = std::time::Instant::now();
        let smtp_host = self.config().smtp_host.clone();
        let smtp_port = self.config().smtp_port;

        // 尝试建立 SMTP 连接
        match self.test_connection().await {
            Ok(_) => {
                let elapsed = start.elapsed().as_millis() as u64;
                Ok(EmailHealthStatus::healthy(smtp_host, smtp_port, elapsed))
            }
            Err(e) => Ok(EmailHealthStatus::unhealthy(
                smtp_host,
                smtp_port,
                e.to_string(),
            )),
        }
    }

    /// 测试 SMTP 连接
    async fn test_connection(&self) -> AppResult<()> {
        let transport = self.build_transport()?;

        tokio::task::spawn_blocking(move || {
            transport
                .test_connection()
                .map_err(|e| errors::AppError::external_service(format!("SMTP connection test failed: {}", e)))
        })
        .await
        .map_err(|e| errors::AppError::internal(format!("Task join error: {}", e)))??;

        Ok(())
    }

    /// 获取配置
    pub fn config(&self) -> &crate::EmailConfig {
        &self.config
    }
}

/// 检查连接状态
pub async fn check_connection(client: &EmailClient) -> bool {
    match client.health_check().await {
        Ok(status) => status.is_healthy(),
        Err(_) => false,
    }
}
