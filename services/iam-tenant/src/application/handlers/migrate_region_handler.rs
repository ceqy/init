use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{MigrateRegionCommand, MigrateRegionResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 区域迁移命令处理器
#[allow(dead_code)]
pub struct MigrateRegionHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

#[allow(dead_code)]
impl MigrateRegionHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: MigrateRegionCommand) -> AppResult<MigrateRegionResponse> {
        info!("Handling MigrateRegionCommand: {}", command.id);

        let tenant_id = command.id.parse::<Uuid>()
            .map_err(|_| AppError::validation("Invalid tenant ID"))?;
        let tenant_id = TenantId::from_uuid(tenant_id);

        let new_region_id = command.new_region_id.parse::<Uuid>()
            .map_err(|_| AppError::validation("Invalid region ID"))?;

        let uow = self.uow_factory.begin().await?;

        let mut tenant = uow
            .tenants()
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        let event = tenant.migrate_region(new_region_id)?;

        uow.tenants().update(&tenant).await?;
        uow.commit().await?;

        self.event_publisher.publish(event.into()).await;

        info!("Tenant region migrated successfully: {}", tenant.id);

        Ok(MigrateRegionResponse { success: true })
    }
}
