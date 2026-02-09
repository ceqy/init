use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{DowngradeSubscriptionCommand, DowngradeSubscriptionResponse};
use crate::domain::entities::{SubscriptionPlan, TenantId};
use crate::domain::repositories::SubscriptionRepository;

/// 降级订阅命令处理器
pub struct DowngradeSubscriptionHandler {
    subscription_repo: Arc<dyn SubscriptionRepository>,
}

impl DowngradeSubscriptionHandler {
    pub fn new(subscription_repo: Arc<dyn SubscriptionRepository>) -> Self {
        Self { subscription_repo }
    }

    pub async fn handle(
        &self,
        command: DowngradeSubscriptionCommand,
    ) -> AppResult<DowngradeSubscriptionResponse> {
        info!(
            "Handling DowngradeSubscriptionCommand for tenant: {}",
            command.tenant_id
        );

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 解析新计划
        let new_plan = command
            .new_plan_id
            .parse::<SubscriptionPlan>()
            .map_err(|e| AppError::validation(format!("Invalid plan: {}", e)))?;

        // 3. 查找订阅
        let mut subscription = self
            .subscription_repo
            .find_by_tenant_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Subscription not found"))?;

        // 4. 降级订阅
        subscription.downgrade(new_plan)?;

        // 5. 保存订阅
        self.subscription_repo.update(&subscription).await?;

        info!("Subscription downgraded successfully for tenant: {}", tenant_id);

        Ok(DowngradeSubscriptionResponse { success: true })
    }
}
