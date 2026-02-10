use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{UpgradeSubscriptionCommand, UpgradeSubscriptionResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 升级订阅命令处理器
pub struct UpgradeSubscriptionHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl UpgradeSubscriptionHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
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

        // 2. 开启事务
        let uow = self.uow_factory.begin().await?;

        // 3. 查找订阅
        let mut subscription = uow
            .subscriptions()
            .find_by_tenant_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Subscription not found"))?;

        // 4. 升级订阅
        use crate::domain::entities::SubscriptionPlan;
        use std::str::FromStr;

        let new_plan = SubscriptionPlan::from_str(&command.new_plan_type)
            .map_err(|e| AppError::validation(format!("Invalid plan type: {}", e)))?;

        let event = subscription.upgrade(new_plan)?;

        // 5. 保存更新
        uow.subscriptions().update(&subscription).await?;

        // 6. 提交事务
        uow.commit().await?;

        self.event_publisher.publish(event.into()).await;

        info!("Subscription upgraded successfully for tenant: {}", tenant_id);

        Ok(UpgradeSubscriptionResponse { success: true })
    }
}
