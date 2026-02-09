use serde::{Deserialize, Serialize};

/// 获取订阅查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetSubscriptionQuery {
    /// 租户 ID
    pub tenant_id: String,
}

/// 订阅 DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionDto {
    /// 订阅 ID
    pub id: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 套餐 ID
    pub plan_id: String,
    /// 计费周期
    pub billing_cycle: String,
    /// 当前周期开始
    pub current_period_start: chrono::DateTime<chrono::Utc>,
    /// 当前周期结束
    pub current_period_end: chrono::DateTime<chrono::Utc>,
    /// Stripe 客户 ID
    pub stripe_customer_id: Option<String>,
    /// 状态
    pub status: String,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
