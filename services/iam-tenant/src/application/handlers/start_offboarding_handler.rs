use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;

use crate::application::commands::{StartOffboardingCommand, StartOffboardingResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 开始下线流程命令处理器
#[allow(dead_code)]
pub struct StartOffboardingHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

#[allow(dead_code)]
impl StartOffboardingHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: StartOffboardingCommand) -> AppResult<StartOffboardingResponse> {
        info!("Handling StartOffboardingCommand: {}", command.id);

        let tenant_id = command.id.parse::<uuid::Uuid>()
            .map_err(|_| AppError::validation("Invalid tenant ID"))?;
        let tenant_id = TenantId::from_uuid(tenant_id);

        let uow = self.uow_factory.begin().await?;

        let mut tenant = uow
            .tenants()
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        let event = tenant.start_offboarding()?;

        uow.tenants().update(&tenant).await?;
        uow.commit().await?;

        self.event_publisher.publish(event.into()).await;

        info!("Tenant offboarding started: {}", tenant.id);

        Ok(StartOffboardingResponse { success: true })
    }
}
