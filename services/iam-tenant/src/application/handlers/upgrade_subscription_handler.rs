use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{UpgradeSubscriptionCommand, UpgradeSubscriptionResponse};
use crate::domain::entities::TenantId;
use crate::domain::repositories::SubscriptionRepository;

/// 升级订阅命令处理器
pub struct UpgradeSubscriptionHandler {
    subscription_repo: Arc<dyn SubscriptionRepository>,
}

impl UpgradeSubscriptionHandler {
    pub fn new(subscription_repo: Arc<dyn SubscriptionRepository>) -> Self {
        Self { subscription_repo }
    }

    pub async fn handle(
        &self,
        command: UpgradeSubscriptionCommand,
    ) -> AppResult<UpgradeSubscriptionResponse> {
        info!("Handling UpgradeSubscriptionCommand for tenant: {}", command.tenant_id);

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找订阅
        let mut subscription = self
            .subscription_repo
            .find_by_tenant_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Subscription not found"))?;

        // 3. 升级订阅 - 解析新套餐类型
        use crate::domain::entities::SubscriptionPlan;
        use std::str::FromStr;
        
        let new_plan = SubscriptionPlan::from_str(&command.new_plan_type)
            .map_err(|e| AppError::validation(format!("Invalid plan type: {}", e)))?;
        
        subscription.upgrade(new_plan)?;

        // 4. 保存更新
        self.subscription_repo.update(&subscription).await?;

        info!("Subscription upgraded successfully for tenant: {}", tenant_id);

        Ok(UpgradeSubscriptionResponse { success: true })
    }
}
