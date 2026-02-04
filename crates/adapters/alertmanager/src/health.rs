//! Alertmanager 健康检查

use crate::client::AlertmanagerClient;
use errors::AppResult;
use serde::{Deserialize, Serialize};
use tracing::debug;

/// 健康检查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertmanagerHealthStatus {
    /// 是否可访问
    pub accessible: bool,
    /// 集群状态
    pub cluster_status: Option<String>,
    /// 版本信息
    pub version: Option<String>,
    /// 响应时间（毫秒）
    pub response_time_ms: Option<u64>,
    /// 错误信息
    pub error: Option<String>,
}

impl AlertmanagerHealthStatus {
    /// 创建健康状态
    pub fn healthy(cluster_status: String, version: String, response_time_ms: u64) -> Self {
        Self {
            accessible: true,
            cluster_status: Some(cluster_status),
            version: Some(version),
            response_time_ms: Some(response_time_ms),
            error: None,
        }
    }

    /// 创建不健康状态
    pub fn unhealthy(error: String) -> Self {
        Self {
            accessible: false,
            cluster_status: None,
            version: None,
            response_time_ms: None,
            error: Some(error),
        }
    }

    /// 检查是否健康
    pub fn is_healthy(&self) -> bool {
        self.accessible && self.error.is_none()
    }
}

impl AlertmanagerClient {
    /// 执行健康检查
    pub async fn health_check(&self) -> AppResult<AlertmanagerHealthStatus> {
        debug!("Performing Alertmanager health check");

        let start = std::time::Instant::now();

        match self.get_status().await {
            Ok(status) => {
                let elapsed = start.elapsed().as_millis() as u64;
                Ok(AlertmanagerHealthStatus::healthy(
                    status.cluster.status,
                    status.version_info.version,
                    elapsed,
                ))
            }
            Err(e) => Ok(AlertmanagerHealthStatus::unhealthy(e.to_string())),
        }
    }
}

/// 检查连接状态
pub async fn check_connection(client: &AlertmanagerClient) -> bool {
    match client.health_check().await {
        Ok(status) => status.is_healthy(),
        Err(_) => false,
    }
}
