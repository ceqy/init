use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;

use crate::application::commands::{UpdateTenantCommand, UpdateTenantResponse};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantRepository;
use crate::infrastructure::events::EventPublisher;

/// 更新租户命令处理器
pub struct UpdateTenantHandler {
    tenant_repo: Arc<dyn TenantRepository>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl UpdateTenantHandler {
    pub fn new(
        tenant_repo: Arc<dyn TenantRepository>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            tenant_repo,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: UpdateTenantCommand) -> AppResult<UpdateTenantResponse> {
        info!("Handling UpdateTenantCommand: {}", command.id);

        // 1. 查找租户
        let tenant_id = command.id.parse::<uuid::Uuid>()
            .map_err(|_| AppError::validation("Invalid tenant ID"))?;
        let tenant_id = TenantId::from_uuid(tenant_id);

        let mut tenant = self
            .tenant_repo
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        // 2. 更新租户信息
        let event = tenant.update_info(command.name, command.description, command.phone)?;

        // 3. 保存更新
        self.tenant_repo.update(&tenant).await?;

        // 4. 发布事件
        self.event_publisher.publish(event.into()).await;

        info!("Tenant updated successfully: {}", tenant.id);

        Ok(UpdateTenantResponse { success: true })
    }
}
