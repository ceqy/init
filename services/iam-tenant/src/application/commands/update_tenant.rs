use serde::{Deserialize, Serialize};

/// 更新租户命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTenantCommand {
    /// 租户 ID
    pub id: String,
    /// 租户名称
    pub name: Option<String>,
    /// 租户描述
    pub description: Option<String>,
    /// 联系电话
    pub phone: Option<String>,
}

/// 更新租户命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTenantResponse {
    /// 是否成功
    pub success: bool,
}
