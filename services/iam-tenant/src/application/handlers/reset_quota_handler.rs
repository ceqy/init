use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{ResetQuotaCommand, ResetQuotaResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 重置配额用量命令处理器
pub struct ResetQuotaHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl ResetQuotaHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: ResetQuotaCommand) -> AppResult<ResetQuotaResponse> {
        info!(
            "Handling ResetQuotaCommand for tenant: {}, resource: {}",
            command.tenant_id, command.resource_type
        );

        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        let uow = self.uow_factory.begin().await?;

        let mut quota = uow
            .quotas()
            .find_by_tenant_and_resource(&tenant_id, &command.resource_type)
            .await?
            .ok_or_else(|| AppError::not_found("Quota not found"))?;

        let event = quota.reset()?;

        uow.quotas().update(&quota).await?;
        uow.commit().await?;

        self.event_publisher.publish(event.into()).await;

        info!("Quota reset for tenant: {}, resource: {}", tenant_id, command.resource_type);

        Ok(ResetQuotaResponse { success: true })
    }
}
