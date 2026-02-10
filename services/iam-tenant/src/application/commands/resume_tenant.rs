use serde::{Deserialize, Serialize};

/// 恢复租户命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeTenantCommand {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeTenantResponse {
    pub success: bool,
}
