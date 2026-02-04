//! 告警查询模块
//!
//! 提供查询当前告警的功能

use crate::client::AlertmanagerClient;
use crate::models::AlertSeverity;
use chrono::{DateTime, Utc};
use errors::{AppError, AppResult};
use serde::Deserialize;
use std::collections::HashMap;
use tracing::debug;

/// 告警状态信息（从 Alertmanager API 返回）
#[derive(Debug, Clone, Deserialize)]
pub struct AlertStatusInfo {
    /// 状态（firing/resolved）
    pub state: String,
    /// 静默者列表
    #[serde(rename = "silencedBy", default)]
    pub silenced_by: Vec<String>,
    /// 抑制者列表
    #[serde(rename = "inhibitedBy", default)]
    pub inhibited_by: Vec<String>,
}

/// 接收者信息
#[derive(Debug, Clone, Deserialize)]
pub struct ReceiverInfo {
    /// 接收者名称
    pub name: String,
}

/// 告警信息（从 Alertmanager 获取）
#[derive(Debug, Clone, Deserialize)]
pub struct AlertInfo {
    /// 告警标签
    pub labels: HashMap<String, String>,
    /// 告警注解
    #[serde(default)]
    pub annotations: HashMap<String, String>,
    /// 开始时间
    #[serde(rename = "startsAt")]
    pub starts_at: DateTime<Utc>,
    /// 结束时间
    #[serde(rename = "endsAt")]
    pub ends_at: DateTime<Utc>,
    /// 更新时间
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    /// 指纹
    pub fingerprint: String,
    /// 接收者列表
    #[serde(default)]
    pub receivers: Vec<ReceiverInfo>,
    /// 状态
    pub status: AlertStatusInfo,
    /// 来源 URL
    #[serde(rename = "generatorURL", default)]
    pub generator_url: Option<String>,
}

impl AlertInfo {
    /// 获取告警名称
    pub fn alertname(&self) -> Option<&str> {
        self.labels.get("alertname").map(|s| s.as_str())
    }

    /// 获取严重级别
    pub fn severity(&self) -> Option<AlertSeverity> {
        self.labels.get("severity").and_then(|s| match s.as_str() {
            "critical" => Some(AlertSeverity::Critical),
            "warning" => Some(AlertSeverity::Warning),
            "info" => Some(AlertSeverity::Info),
            _ => None,
        })
    }

    /// 获取摘要
    pub fn summary(&self) -> Option<&str> {
        self.annotations.get("summary").map(|s| s.as_str())
    }

    /// 获取描述
    pub fn description(&self) -> Option<&str> {
        self.annotations.get("description").map(|s| s.as_str())
    }

    /// 检查是否被静默
    pub fn is_silenced(&self) -> bool {
        !self.status.silenced_by.is_empty()
    }

    /// 检查是否被抑制
    pub fn is_inhibited(&self) -> bool {
        !self.status.inhibited_by.is_empty()
    }

    /// 检查是否正在触发
    pub fn is_firing(&self) -> bool {
        self.status.state == "active" || self.status.state == "firing"
    }
}

/// 告警组
#[derive(Debug, Clone, Deserialize)]
pub struct AlertGroup {
    /// 组标签
    pub labels: HashMap<String, String>,
    /// 接收者
    pub receiver: ReceiverInfo,
    /// 组内告警
    pub alerts: Vec<AlertInfo>,
}

impl AlertmanagerClient {
    /// 获取所有告警
    pub async fn get_alerts(&self) -> AppResult<Vec<AlertInfo>> {
        self.get_alerts_filtered(None, None, None, None).await
    }

    /// 获取告警（带过滤条件）
    ///
    /// # 参数
    /// - `active`: 是否包含活跃告警
    /// - `silenced`: 是否包含被静默的告警
    /// - `inhibited`: 是否包含被抑制的告警
    /// - `filter`: 标签过滤器（如 `alertname="HighMemory"`）
    pub async fn get_alerts_filtered(
        &self,
        active: Option<bool>,
        silenced: Option<bool>,
        inhibited: Option<bool>,
        filter: Option<&[&str]>,
    ) -> AppResult<Vec<AlertInfo>> {
        debug!("Getting alerts from Alertmanager");

        let mut params = Vec::new();
        if let Some(v) = active {
            params.push(format!("active={}", v));
        }
        if let Some(v) = silenced {
            params.push(format!("silenced={}", v));
        }
        if let Some(v) = inhibited {
            params.push(format!("inhibited={}", v));
        }
        if let Some(filters) = filter {
            for f in filters {
                params.push(format!("filter={}", f));
            }
        }

        let url = if params.is_empty() {
            format!("{}/alerts", self.api_base())
        } else {
            format!("{}/alerts?{}", self.api_base(), params.join("&"))
        };

        let mut req = self.http_client().get(&url);

        if let Some((username, password)) = self.basic_auth() {
            req = req.basic_auth(username, Some(password));
        }

        let response = req
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to get alerts: {}", e)))?;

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

        let alerts: Vec<AlertInfo> = response
            .json()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse alerts: {}", e)))?;

        debug!("Retrieved {} alerts", alerts.len());
        Ok(alerts)
    }

    /// 获取活跃告警（不包含静默和抑制的）
    pub async fn get_active_alerts(&self) -> AppResult<Vec<AlertInfo>> {
        self.get_alerts_filtered(Some(true), Some(false), Some(false), None)
            .await
    }

    /// 获取告警组
    pub async fn get_alert_groups(&self) -> AppResult<Vec<AlertGroup>> {
        debug!("Getting alert groups from Alertmanager");

        let url = format!("{}/alerts/groups", self.api_base());
        let mut req = self.http_client().get(&url);

        if let Some((username, password)) = self.basic_auth() {
            req = req.basic_auth(username, Some(password));
        }

        let response = req
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to get alert groups: {}", e)))?;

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

        let groups: Vec<AlertGroup> = response.json().await.map_err(|e| {
            AppError::external_service(format!("Failed to parse alert groups: {}", e))
        })?;

        debug!("Retrieved {} alert groups", groups.len());
        Ok(groups)
    }

    /// 按告警名称获取告警
    pub async fn get_alerts_by_name(&self, alertname: &str) -> AppResult<Vec<AlertInfo>> {
        let filter = format!("alertname=\"{}\"", alertname);
        self.get_alerts_filtered(None, None, None, Some(&[&filter]))
            .await
    }

    /// 按严重级别获取告警
    pub async fn get_alerts_by_severity(&self, severity: AlertSeverity) -> AppResult<Vec<AlertInfo>> {
        let filter = format!("severity=\"{}\"", severity.as_str());
        self.get_alerts_filtered(None, None, None, Some(&[&filter]))
            .await
    }
}
