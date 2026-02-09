use serde::{Deserialize, Serialize};

/// 获取租户查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTenantQuery {
    /// 租户 ID
    pub id: String,
}

/// 租户 DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantDto {
    /// 租户 ID
    pub id: String,
    /// 租户名称
    pub name: String,
    /// 租户标识
    pub slug: String,
    /// 自定义域名
    pub domain: Option<String>,
    /// 租户描述
    pub description: Option<String>,
    /// Logo URL
    pub logo_url: Option<String>,
    /// 网站
    pub website: Option<String>,
    /// 联系邮箱
    pub contact_email: Option<String>,
    /// 联系电话
    pub contact_phone: Option<String>,
    /// 父租户 ID
    pub parent_tenant_id: Option<String>,
    /// 层级级别
    pub hierarchy_level: u8,
    /// 区域 ID
    pub region_id: String,
    /// 隔离级别
    pub isolation_level: String,
    /// 状态
    pub status: String,
    /// 试用开始时间
    pub trial_start_date: Option<chrono::DateTime<chrono::Utc>>,
    /// 试用结束时间
    pub trial_end_date: Option<chrono::DateTime<chrono::Utc>>,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// 创建者
    pub created_by: Option<String>,
    /// 更新者
    pub updated_by: Option<String>,
}
