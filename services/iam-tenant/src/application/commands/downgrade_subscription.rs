use serde::{Deserialize, Serialize};

/// 降级订阅命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DowngradeSubscriptionCommand {
    pub tenant_id: String,
    pub new_plan_id: String,
}

/// 降级订阅响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DowngradeSubscriptionResponse {
    pub success: bool,
}
