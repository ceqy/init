use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{DowngradeSubscriptionCommand, DowngradeSubscriptionResponse};
use crate::domain::entities::{SubscriptionPlan, TenantId};
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 降级订阅命令处理器
pub struct DowngradeSubscriptionHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl DowngradeSubscriptionHandler {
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

        // 3. 开启事务
        let uow = self.uow_factory.begin().await?;

        // 4. 查找订阅
        let mut subscription = uow
            .subscriptions()
            .find_by_tenant_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Subscription not found"))?;

        // 5. 降级订阅
        let event = subscription.downgrade(new_plan)?;

        // 6. 保存订阅
        uow.subscriptions().update(&subscription).await?;

        // 7. 提交事务
        uow.commit().await?;

        self.event_publisher.publish(event.into()).await;

        info!("Subscription downgraded successfully for tenant: {}", tenant_id);

        Ok(DowngradeSubscriptionResponse { success: true })
    }
}
