use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{DeleteTenantCommand, DeleteTenantResponse};
use crate::domain::entities::TenantId;
use crate::domain::events::TenantEvent;
use crate::domain::repositories::TenantRepository;
use crate::infrastructure::events::EventPublisher;

/// 删除租户命令处理器
pub struct DeleteTenantHandler {
    tenant_repo: Arc<dyn TenantRepository>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl DeleteTenantHandler {
    pub fn new(
        tenant_repo: Arc<dyn TenantRepository>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            tenant_repo,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: DeleteTenantCommand) -> AppResult<DeleteTenantResponse> {
        info!("Handling DeleteTenantCommand: {}", command.id);

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 获取租户信息用于事件
        let tenant = self
            .tenant_repo
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        // 3. 删除租户
        self.tenant_repo.delete(&tenant_id).await?;

        // 4. 发布事件
        let event = TenantEvent::Deleted {
            id: tenant.id.to_string(),
            slug: tenant.slug,
        };
        self.event_publisher.publish(event.into()).await;

        info!("Tenant deleted successfully: {}", tenant_id);

        Ok(DeleteTenantResponse { success: true })
    }
}
