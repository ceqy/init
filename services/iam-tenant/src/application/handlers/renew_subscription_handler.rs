use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{RenewSubscriptionCommand, RenewSubscriptionResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 续订命令处理器
#[allow(dead_code)]
pub struct RenewSubscriptionHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

#[allow(dead_code)]
impl RenewSubscriptionHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: RenewSubscriptionCommand) -> AppResult<RenewSubscriptionResponse> {
        info!("Handling RenewSubscriptionCommand for tenant: {}", command.tenant_id);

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

        let event = subscription.renew()?;

        uow.subscriptions().update(&subscription).await?;
        uow.commit().await?;

        let new_period_end = subscription.current_period_end.to_rfc3339();

        self.event_publisher.publish(event.into()).await;

        info!("Subscription renewed for tenant: {}", tenant_id);

        Ok(RenewSubscriptionResponse {
            success: true,
            new_period_end,
        })
    }
}
