use serde::{Deserialize, Serialize};

/// 获取配置查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetConfigQuery {
    /// 租户 ID
    pub tenant_id: String,
    /// 配置类型
    pub config_type: String,
}

/// 配置 DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigDto {
    /// 配置 ID
    pub id: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 配置类型
    pub config_type: String,
    /// 配置数据
    pub config_data: String,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
