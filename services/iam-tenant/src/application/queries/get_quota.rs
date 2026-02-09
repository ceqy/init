use serde::{Deserialize, Serialize};

/// 获取配额查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetQuotaQuery {
    /// 租户 ID
    pub tenant_id: String,
    /// 配额键
    pub resource_type: String,
}

/// 配额 DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaDto {
    /// 配额 ID
    pub id: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 配额键
    pub quota_key: String,
    /// 限制值
    pub limit_value: i64,
    /// 当前使用量
    pub current_usage: i64,
    /// 重置周期
    pub reset_period: Option<String>,
    /// 上次重置时间
    pub last_reset_at: Option<chrono::DateTime<chrono::Utc>>,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
