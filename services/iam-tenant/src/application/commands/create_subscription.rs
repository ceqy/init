use serde::{Deserialize, Serialize};

/// 创建订阅命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSubscriptionCommand {
    /// 租户 ID
    pub tenant_id: String,
    /// 套餐类型 (Free, Growth, Pro, Enterprise)
    pub plan_type: String,
    /// 计费周期 (Monthly, Yearly)
    pub billing_cycle: Option<String>,
}

/// 创建订阅命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSubscriptionResponse {
    /// 订阅 ID
    pub id: String,
}
