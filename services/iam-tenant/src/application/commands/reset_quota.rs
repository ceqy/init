use serde::{Deserialize, Serialize};

/// 重置配额用量命令
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResetQuotaCommand {
    pub tenant_id: String,
    pub resource_type: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResetQuotaResponse {
    pub success: bool,
}
