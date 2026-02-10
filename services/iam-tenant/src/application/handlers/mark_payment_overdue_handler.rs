use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;

use crate::application::commands::{MarkPaymentOverdueCommand, MarkPaymentOverdueResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 标记支付逾期命令处理器
#[allow(dead_code)]
pub struct MarkPaymentOverdueHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

#[allow(dead_code)]
impl MarkPaymentOverdueHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: MarkPaymentOverdueCommand) -> AppResult<MarkPaymentOverdueResponse> {
        info!("Handling MarkPaymentOverdueCommand: {}", command.id);

        let tenant_id = command.id.parse::<uuid::Uuid>()
            .map_err(|_| AppError::validation("Invalid tenant ID"))?;
        let tenant_id = TenantId::from_uuid(tenant_id);

        let uow = self.uow_factory.begin().await?;

        let mut tenant = uow
            .tenants()
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        let event = tenant.mark_payment_overdue()?;

        uow.tenants().update(&tenant).await?;
        uow.commit().await?;

        self.event_publisher.publish(event.into()).await;

        info!("Tenant marked as payment overdue: {}", tenant.id);

        Ok(MarkPaymentOverdueResponse { success: true })
    }
}
