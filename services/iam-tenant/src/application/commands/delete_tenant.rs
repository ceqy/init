use serde::{Deserialize, Serialize};

/// 删除租户命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteTenantCommand {
    pub id: String,
}

/// 删除租户响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteTenantResponse {
    pub success: bool,
}
