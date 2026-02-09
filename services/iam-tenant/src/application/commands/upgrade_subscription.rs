use serde::{Deserialize, Serialize};

/// 升级订阅命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeSubscriptionCommand {
    /// 租户 ID
    pub tenant_id: String,
    /// 新套餐类型
    pub new_plan_type: String,
}

/// 升级订阅命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeSubscriptionResponse {
    /// 是否成功
    pub success: bool,
}
