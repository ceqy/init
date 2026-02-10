use serde::{Deserialize, Serialize};

/// 恢复租户命令
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeTenantCommand {
    pub id: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeTenantResponse {
    pub success: bool,
}
