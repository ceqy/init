use serde::{Deserialize, Serialize};

/// 续订命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenewSubscriptionCommand {
    pub tenant_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenewSubscriptionResponse {
    pub success: bool,
    pub new_period_end: String,
}
