use serde::{Deserialize, Serialize};

/// 续订命令
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenewSubscriptionCommand {
    pub tenant_id: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenewSubscriptionResponse {
    pub success: bool,
    pub new_period_end: String,
}
