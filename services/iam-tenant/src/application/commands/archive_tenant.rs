use serde::{Deserialize, Serialize};

/// 归档租户命令
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveTenantCommand {
    pub id: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveTenantResponse {
    pub success: bool,
}
