//! Alertmanager 静默管理
//!
//! 提供告警静默的创建、查询和删除功能

use crate::client::AlertmanagerClient;
use chrono::{DateTime, Duration, Utc};
use errors::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// 静默匹配器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SilenceMatcher {
    /// 标签名
    pub name: String,
    /// 匹配值
    pub value: String,
    /// 是否为正则表达式匹配
    #[serde(rename = "isRegex")]
    pub is_regex: bool,
    /// 是否为相等匹配（false 表示不等于）
    #[serde(rename = "isEqual", default = "default_is_equal")]
    pub is_equal: bool,
}

fn default_is_equal() -> bool {
    true
}

impl SilenceMatcher {
    /// 创建精确匹配器
    pub fn exact(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            is_regex: false,
            is_equal: true,
        }
    }

    /// 创建正则匹配器
    pub fn regex(name: impl Into<String>, pattern: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: pattern.into(),
            is_regex: true,
            is_equal: true,
        }
    }

    /// 创建不等于匹配器
    pub fn not_equal(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            is_regex: false,
            is_equal: false,
        }
    }
}

/// 静默状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SilenceState {
    /// 活跃
    Active,
    /// 待生效
    Pending,
    /// 已过期
    Expired,
}

/// 创建静默请求
#[derive(Debug, Clone, Serialize)]
pub struct CreateSilenceRequest {
    /// 匹配器列表
    pub matchers: Vec<SilenceMatcher>,
    /// 开始时间
    #[serde(rename = "startsAt")]
    pub starts_at: DateTime<Utc>,
    /// 结束时间
    #[serde(rename = "endsAt")]
    pub ends_at: DateTime<Utc>,
    /// 创建者
    #[serde(rename = "createdBy")]
    pub created_by: String,
    /// 备注
    pub comment: String,
}

impl CreateSilenceRequest {
    /// 创建新的静默请求
    pub fn new(
        matchers: Vec<SilenceMatcher>,
        duration: Duration,
        created_by: impl Into<String>,
        comment: impl Into<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            matchers,
            starts_at: now,
            ends_at: now + duration,
            created_by: created_by.into(),
            comment: comment.into(),
        }
    }

    /// 创建按告警名称静默的请求
    pub fn for_alertname(
        alertname: impl Into<String>,
        duration: Duration,
        created_by: impl Into<String>,
        comment: impl Into<String>,
    ) -> Self {
        Self::new(
            vec![SilenceMatcher::exact("alertname", alertname)],
            duration,
            created_by,
            comment,
        )
    }

    /// 设置自定义时间范围
    pub fn with_time_range(mut self, starts_at: DateTime<Utc>, ends_at: DateTime<Utc>) -> Self {
        self.starts_at = starts_at;
        self.ends_at = ends_at;
        self
    }

    /// 添加匹配器
    pub fn with_matcher(mut self, matcher: SilenceMatcher) -> Self {
        self.matchers.push(matcher);
        self
    }
}

/// 静默信息
#[derive(Debug, Clone, Deserialize)]
pub struct Silence {
    /// 静默 ID
    pub id: String,
    /// 匹配器列表
    pub matchers: Vec<SilenceMatcher>,
    /// 开始时间
    #[serde(rename = "startsAt")]
    pub starts_at: DateTime<Utc>,
    /// 结束时间
    #[serde(rename = "endsAt")]
    pub ends_at: DateTime<Utc>,
    /// 更新时间
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    /// 创建者
    #[serde(rename = "createdBy")]
    pub created_by: String,
    /// 备注
    pub comment: String,
    /// 状态
    pub status: SilenceStatus,
}

/// 静默状态信息
#[derive(Debug, Clone, Deserialize)]
pub struct SilenceStatus {
    /// 状态
    pub state: SilenceState,
}

/// 创建静默响应
#[derive(Debug, Clone, Deserialize)]
pub struct CreateSilenceResponse {
    /// 静默 ID
    #[serde(rename = "silenceID")]
    pub silence_id: String,
}

impl AlertmanagerClient {
    /// 创建静默
    pub async fn create_silence(&self, request: CreateSilenceRequest) -> AppResult<String> {
        debug!("Creating silence with {} matchers", request.matchers.len());

        let url = format!("{}/silences", self.api_base());
        let mut req = self.http_client().post(&url).json(&request);

        if let Some((username, password)) = self.basic_auth() {
            req = req.basic_auth(username, Some(password));
        }

        let response = req
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to create silence: {}", e)))?;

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

        let result: CreateSilenceResponse = response
            .json()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse response: {}", e)))?;

        debug!("Created silence with ID: {}", result.silence_id);
        Ok(result.silence_id)
    }

    /// 获取所有静默
    pub async fn get_silences(&self) -> AppResult<Vec<Silence>> {
        self.get_silences_filtered(None).await
    }

    /// 获取静默（可选过滤）
    pub async fn get_silences_filtered(&self, filter: Option<&[&str]>) -> AppResult<Vec<Silence>> {
        debug!("Getting silences");

        let mut url = format!("{}/silences", self.api_base());
        if let Some(filters) = filter {
            let filter_str = filters.join("&filter=");
            url = format!("{}?filter={}", url, filter_str);
        }

        let mut req = self.http_client().get(&url);

        if let Some((username, password)) = self.basic_auth() {
            req = req.basic_auth(username, Some(password));
        }

        let response = req
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to get silences: {}", e)))?;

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

        let silences: Vec<Silence> = response
            .json()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse silences: {}", e)))?;

        debug!("Retrieved {} silences", silences.len());
        Ok(silences)
    }

    /// 获取单个静默
    pub async fn get_silence(&self, silence_id: &str) -> AppResult<Silence> {
        debug!("Getting silence: {}", silence_id);

        let url = format!("{}/silence/{}", self.api_base(), silence_id);
        let mut req = self.http_client().get(&url);

        if let Some((username, password)) = self.basic_auth() {
            req = req.basic_auth(username, Some(password));
        }

        let response = req
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to get silence: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            if status.as_u16() == 404 {
                return Err(AppError::not_found(format!(
                    "Silence not found: {}",
                    silence_id
                )));
            }
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::external_service(format!(
                "Alertmanager returned error {}: {}",
                status, body
            )));
        }

        let silence: Silence = response
            .json()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse silence: {}", e)))?;

        Ok(silence)
    }

    /// 删除静默
    pub async fn delete_silence(&self, silence_id: &str) -> AppResult<()> {
        debug!("Deleting silence: {}", silence_id);

        let url = format!("{}/silence/{}", self.api_base(), silence_id);
        let mut req = self.http_client().delete(&url);

        if let Some((username, password)) = self.basic_auth() {
            req = req.basic_auth(username, Some(password));
        }

        let response = req
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to delete silence: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            if status.as_u16() == 404 {
                return Err(AppError::not_found(format!(
                    "Silence not found: {}",
                    silence_id
                )));
            }
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::external_service(format!(
                "Alertmanager returned error {}: {}",
                status, body
            )));
        }

        debug!("Deleted silence: {}", silence_id);
        Ok(())
    }

    /// 静默指定告警名称
    ///
    /// 便捷方法，快速创建按告警名称的静默
    pub async fn silence_alert(
        &self,
        alertname: &str,
        duration: Duration,
        created_by: &str,
        comment: &str,
    ) -> AppResult<String> {
        let request =
            CreateSilenceRequest::for_alertname(alertname, duration, created_by, comment);
        self.create_silence(request).await
    }
}
