use serde::{Deserialize, Serialize};

/// 获取功能开关查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFeatureFlagQuery {
    /// 租户 ID
    pub tenant_id: String,
    /// 功能键
    pub feature_key: String,
}

/// 功能开关 DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlagDto {
    /// 功能开关 ID
    pub id: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 功能键
    pub feature_key: String,
    /// 是否启用
    pub enabled: bool,
    /// 配置
    pub config: Option<String>,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
