use serde::{Deserialize, Serialize};

/// 激活租户命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivateTenantCommand {
    /// 租户 ID
    pub id: String,
}

/// 激活租户命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivateTenantResponse {
    /// 是否成功
    pub success: bool,
}
