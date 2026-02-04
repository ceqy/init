//! Alertmanager 数据模型

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 告警严重级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertSeverity {
    /// 严重
    Critical,
    /// 警告
    Warning,
    /// 信息
    Info,
}

impl AlertSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Critical => "critical",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }
}

impl Default for AlertSeverity {
    fn default() -> Self {
        Self::Warning
    }
}

/// 告警状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertStatus {
    /// 触发中
    Firing,
    /// 已解除
    Resolved,
}

/// Alertmanager 告警
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    /// 告警标签（用于标识和分组）
    pub labels: HashMap<String, String>,
    /// 告警注解（附加信息）
    #[serde(default)]
    pub annotations: HashMap<String, String>,
    /// 告警开始时间
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<DateTime<Utc>>,
    /// 告警结束时间（设置此字段表示告警已解除）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<DateTime<Utc>>,
    /// 告警来源 URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generator_url: Option<String>,
}

impl Alert {
    /// 创建新告警
    pub fn new(alertname: impl Into<String>) -> Self {
        let mut labels = HashMap::new();
        labels.insert("alertname".to_string(), alertname.into());

        Self {
            labels,
            annotations: HashMap::new(),
            starts_at: Some(Utc::now()),
            ends_at: None,
            generator_url: None,
        }
    }

    /// 添加标签
    pub fn with_label(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.labels.insert(key.into(), value.into());
        self
    }

    /// 设置严重级别
    pub fn with_severity(self, severity: AlertSeverity) -> Self {
        self.with_label("severity", severity.as_str())
    }

    /// 添加注解
    pub fn with_annotation(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.annotations.insert(key.into(), value.into());
        self
    }

    /// 设置摘要
    pub fn with_summary(self, summary: impl Into<String>) -> Self {
        self.with_annotation("summary", summary)
    }

    /// 设置描述
    pub fn with_description(self, description: impl Into<String>) -> Self {
        self.with_annotation("description", description)
    }

    /// 设置来源 URL
    pub fn with_generator_url(mut self, url: impl Into<String>) -> Self {
        self.generator_url = Some(url.into());
        self
    }

    /// 标记告警为已解除
    pub fn resolve(mut self) -> Self {
        self.ends_at = Some(Utc::now());
        self
    }

    /// 检查告警是否已解除
    pub fn is_resolved(&self) -> bool {
        self.ends_at.is_some()
    }
}

/// Alertmanager 状态响应
#[derive(Debug, Clone, Deserialize)]
pub struct AlertmanagerStatus {
    pub cluster: ClusterStatus,
    #[serde(rename = "versionInfo")]
    pub version_info: VersionInfo,
    pub uptime: String,
}

/// 集群状态
#[derive(Debug, Clone, Deserialize)]
pub struct ClusterStatus {
    pub status: String,
    #[serde(default)]
    pub peers: Vec<PeerInfo>,
}

/// 节点信息
#[derive(Debug, Clone, Deserialize)]
pub struct PeerInfo {
    pub name: String,
    pub address: String,
}

/// 版本信息
#[derive(Debug, Clone, Deserialize)]
pub struct VersionInfo {
    pub version: String,
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub branch: String,
    #[serde(rename = "buildUser", default)]
    pub build_user: String,
    #[serde(rename = "buildDate", default)]
    pub build_date: String,
    #[serde(rename = "goVersion", default)]
    pub go_version: String,
}
