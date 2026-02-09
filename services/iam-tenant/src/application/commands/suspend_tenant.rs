use serde::{Deserialize, Serialize};

/// 暂停租户命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuspendTenantCommand {
    /// 租户 ID
    pub id: String,
    /// 暂停原因
    pub reason: Option<String>,
}

/// 暂停租户命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuspendTenantResponse {
    /// 是否成功
    pub success: bool,
}
