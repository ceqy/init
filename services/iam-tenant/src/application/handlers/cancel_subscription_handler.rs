use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{CancelSubscriptionCommand, CancelSubscriptionResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 取消订阅命令处理器
#[allow(dead_code)]
pub struct CancelSubscriptionHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

#[allow(dead_code)]
impl CancelSubscriptionHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: CancelSubscriptionCommand) -> AppResult<CancelSubscriptionResponse> {
        info!("Handling CancelSubscriptionCommand for tenant: {}", command.tenant_id);

        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        let uow = self.uow_factory.begin().await?;

        let mut subscription = uow
            .subscriptions()
            .find_by_tenant_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Subscription not found"))?;

        let event = subscription.cancel(command.immediate)?;

        uow.subscriptions().update(&subscription).await?;
        uow.commit().await?;

        self.event_publisher.publish(event.into()).await;

        info!("Subscription cancelled for tenant: {}", tenant_id);

        Ok(CancelSubscriptionResponse { success: true })
    }
}
