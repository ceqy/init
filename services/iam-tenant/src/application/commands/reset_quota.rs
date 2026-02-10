use serde::{Deserialize, Serialize};

/// 重置配额用量命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResetQuotaCommand {
    pub tenant_id: String,
    pub resource_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResetQuotaResponse {
    pub success: bool,
}
