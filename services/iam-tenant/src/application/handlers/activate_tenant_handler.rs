use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;

use crate::application::commands::{ActivateTenantCommand, ActivateTenantResponse};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantRepository;
use crate::infrastructure::events::EventPublisher;

/// 激活租户命令处理器
pub struct ActivateTenantHandler {
    tenant_repo: Arc<dyn TenantRepository>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl ActivateTenantHandler {
    pub fn new(
        tenant_repo: Arc<dyn TenantRepository>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            tenant_repo,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: ActivateTenantCommand) -> AppResult<ActivateTenantResponse> {
        info!("Handling ActivateTenantCommand: {}", command.id);

        // 1. 查找租户
        let tenant_id = command.id.parse::<uuid::Uuid>()
            .map_err(|_| AppError::validation("Invalid tenant ID"))?;
        let tenant_id = TenantId::from_uuid(tenant_id);

        let mut tenant = self
            .tenant_repo
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        // 2. 激活租户
        let event = tenant.activate()?;

        // 3. 保存更新
        self.tenant_repo.update(&tenant).await?;

        // 4. 发布事件
        self.event_publisher.publish(event.into()).await;

        info!("Tenant activated successfully: {}", tenant.id);

        Ok(ActivateTenantResponse { success: true })
    }
}
