use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{GetSubscriptionQuery, SubscriptionDto};
use crate::domain::entities::TenantId;
use crate::domain::repositories::SubscriptionRepository;

/// 获取订阅查询处理器
pub struct GetSubscriptionHandler {
    subscription_repo: Arc<dyn SubscriptionRepository>,
}

impl GetSubscriptionHandler {
    pub fn new(subscription_repo: Arc<dyn SubscriptionRepository>) -> Self {
        Self { subscription_repo }
    }

    pub async fn handle(&self, query: GetSubscriptionQuery) -> AppResult<SubscriptionDto> {
        info!("Handling GetSubscriptionQuery for tenant: {}", query.tenant_id);

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&query.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找订阅
        let subscription = self
            .subscription_repo
            .find_by_tenant_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Subscription not found"))?;

        // 3. 转换为 DTO
        Ok(SubscriptionDto {
            id: subscription.id.to_string(),
            tenant_id: subscription.tenant_id.to_string(),
            plan_id: subscription.plan_id.to_string(),
            billing_cycle: subscription.billing_cycle.to_string(),
            current_period_start: subscription.current_period_start,
            current_period_end: subscription.current_period_end,
            stripe_customer_id: subscription.stripe_customer_id.clone(),
            status: subscription.status.to_string(),
            created_at: subscription.audit_info.created_at,
            updated_at: subscription.audit_info.updated_at,
        })
    }
}
