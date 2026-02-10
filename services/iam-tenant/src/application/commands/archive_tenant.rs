use serde::{Deserialize, Serialize};

/// 归档租户命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveTenantCommand {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveTenantResponse {
    pub success: bool,
}
