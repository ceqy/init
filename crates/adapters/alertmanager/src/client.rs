//! Alertmanager 客户端

use crate::config::AlertmanagerConfig;
use crate::models::{Alert, AlertSeverity, AlertmanagerStatus};
use errors::{AppError, AppResult};
use reqwest::Client;
use std::time::Duration;
use tracing::{debug, info};

/// Alertmanager 客户端
pub struct AlertmanagerClient {
    client: Client,
    config: AlertmanagerConfig,
    api_base: String,
}

impl AlertmanagerClient {
    /// 创建新的 Alertmanager 客户端
    pub async fn new(config: AlertmanagerConfig) -> AppResult<Self> {
        let endpoint = config.effective_endpoint();
        info!("Connecting to Alertmanager at {}", endpoint);

        let client_builder = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs));

        if config.username.is_some() && config.password.is_some() {
            debug!("Basic authentication configured");
        }

        let client = client_builder
            .build()
            .map_err(|e| AppError::internal(format!("Failed to create HTTP client: {}", e)))?;

        let api_base = format!("{}/api/v2", endpoint.trim_end_matches('/'));

        info!("Successfully initialized Alertmanager client");
        Ok(Self {
            client,
            config,
            api_base,
        })
    }

    /// 发送告警
    ///
    /// 向 Alertmanager 发送一个或多个告警
    pub async fn send_alert(&self, alert: Alert) -> AppResult<()> {
        self.send_alerts(vec![alert]).await
    }

    /// 批量发送告警
    pub async fn send_alerts(&self, alerts: Vec<Alert>) -> AppResult<()> {
        if alerts.is_empty() {
            return Ok(());
        }

        debug!("Sending {} alert(s) to Alertmanager", alerts.len());

        let url = format!("{}/alerts", self.api_base);
        let mut request = self.client.post(&url).json(&alerts);

        if let (Some(username), Some(password)) = (&self.config.username, &self.config.password) {
            request = request.basic_auth(username, Some(password));
        }

        let response = request
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to send alerts: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::external_service(format!(
                "Alertmanager returned error {}: {}",
                status, body
            )));
        }

        debug!("Successfully sent {} alert(s)", alerts.len());
        Ok(())
    }

    /// 解除告警
    ///
    /// 通过发送带有 ends_at 时间戳的告警来解除告警
    pub async fn resolve_alert(&self, alertname: &str) -> AppResult<()> {
        debug!("Resolving alert: {}", alertname);

        let alert = Alert::new(alertname).resolve();
        self.send_alert(alert).await?;

        debug!("Successfully resolved alert: {}", alertname);
        Ok(())
    }

    /// 解除带有特定标签的告警
    pub async fn resolve_alert_with_labels(
        &self,
        alertname: &str,
        labels: Vec<(&str, &str)>,
    ) -> AppResult<()> {
        debug!("Resolving alert with labels: {}", alertname);

        let mut alert = Alert::new(alertname);
        for (key, value) in labels {
            alert = alert.with_label(key, value);
        }
        let alert = alert.resolve();

        self.send_alert(alert).await?;

        debug!("Successfully resolved alert: {}", alertname);
        Ok(())
    }

    /// 发送简单告警
    ///
    /// 便捷方法，用于快速发送带有基本信息的告警
    pub async fn send_simple_alert(
        &self,
        alertname: &str,
        severity: AlertSeverity,
        summary: &str,
        description: Option<&str>,
    ) -> AppResult<()> {
        let mut alert = Alert::new(alertname)
            .with_severity(severity)
            .with_summary(summary);

        if let Some(desc) = description {
            alert = alert.with_description(desc);
        }

        self.send_alert(alert).await
    }

    /// 获取 Alertmanager 状态
    pub async fn get_status(&self) -> AppResult<AlertmanagerStatus> {
        debug!("Getting Alertmanager status");

        let url = format!("{}/status", self.api_base);
        let mut request = self.client.get(&url);

        if let (Some(username), Some(password)) = (&self.config.username, &self.config.password) {
            request = request.basic_auth(username, Some(password));
        }

        let response = request
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to get status: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::external_service(format!(
                "Alertmanager returned error {}: {}",
                status, body
            )));
        }

        let status = response
            .json::<AlertmanagerStatus>()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse status: {}", e)))?;

        debug!("Alertmanager version: {}", status.version_info.version);
        Ok(status)
    }

    /// 获取配置
    pub fn config(&self) -> &AlertmanagerConfig {
        &self.config
    }

    /// 获取 API 基础路径（供其他模块使用）
    pub(crate) fn api_base(&self) -> &str {
        &self.api_base
    }

    /// 获取 HTTP 客户端（供其他模块使用）
    pub(crate) fn http_client(&self) -> &Client {
        &self.client
    }

    /// 获取基础认证信息（供其他模块使用）
    pub(crate) fn basic_auth(&self) -> Option<(&str, &str)> {
        match (&self.config.username, &self.config.password) {
            (Some(u), Some(p)) => Some((u.as_str(), p.as_str())),
            _ => None,
        }
    }
}
