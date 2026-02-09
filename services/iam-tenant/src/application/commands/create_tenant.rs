use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 创建租户命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTenantCommand {
    /// 租户名称
    pub name: String,
    /// 租户标识（URL slug）
    pub slug: String,
    /// 租户描述
    pub description: Option<String>,
    /// 联系邮箱
    pub email: Option<String>,
    /// 联系电话
    pub phone: Option<String>,
    /// 父租户 ID
    pub parent_tenant_id: Option<String>,
    /// 区域 ID
    pub region_id: Uuid,
    /// 隔离级别
    pub isolation_level: Option<String>,
}

/// 创建租户命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTenantResponse {
    /// 租户 ID
    pub id: String,
}
