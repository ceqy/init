//! Elasticsearch 健康检查

use crate::client::ElasticsearchClient;
use errors::AppResult;
use serde_json::Value;
use tracing::debug;

/// 健康检查结果
#[derive(Debug, Clone)]
pub struct HealthCheckResult {
    pub healthy: bool,
    pub cluster_name: Option<String>,
    pub status: Option<String>,
    pub message: String,
}

impl ElasticsearchClient {
    /// 执行健康检查
    pub async fn health_check(&self) -> AppResult<HealthCheckResult> {
        debug!("Performing Elasticsearch health check");

        let response = self
            .inner()
            .cluster()
            .health(elasticsearch::cluster::ClusterHealthParts::None)
            .send()
            .await;

        match response {
            Ok(resp) => {
                if resp.status_code().is_success() {
                    let body: Value = resp.json().await.unwrap_or_default();
                    let cluster_name = body.get("cluster_name").and_then(|v| v.as_str()).map(String::from);
                    let status = body.get("status").and_then(|v| v.as_str()).map(String::from);

                    Ok(HealthCheckResult {
                        healthy: true,
                        cluster_name,
                        status,
                        message: "Elasticsearch cluster is healthy".to_string(),
                    })
                } else {
                    Ok(HealthCheckResult {
                        healthy: false,
                        cluster_name: None,
                        status: None,
                        message: format!("Health check failed: {}", resp.status_code()),
                    })
                }
            }
            Err(e) => Ok(HealthCheckResult {
                healthy: false,
                cluster_name: None,
                status: None,
                message: format!("Connection failed: {}", e),
            }),
        }
    }
}

/// 检查 Elasticsearch 连接状态
pub async fn check_connection(client: &ElasticsearchClient) -> bool {
    match client.health_check().await {
        Ok(result) => result.healthy,
        Err(_) => false,
    }
}
