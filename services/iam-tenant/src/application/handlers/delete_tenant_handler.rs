use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{DeleteTenantCommand, DeleteTenantResponse};
use crate::domain::entities::TenantId;
use crate::domain::events::TenantEvent;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 删除租户命令处理器
pub struct DeleteTenantHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl DeleteTenantHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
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

        // 2. 开始事务
        let uow = self.uow_factory.begin().await?;

        // 3. 获取租户信息用于事件
        let tenant = uow
            .tenants()
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        // 4. 删除租户
        uow.tenants().delete(&tenant_id).await?;

        // 5. 提交事务
        uow.commit().await?;

        // 6. 事务提交后发布事件
        let event = TenantEvent::Deleted {
            id: tenant.id.to_string(),
            slug: tenant.slug.to_string(),
        };
        self.event_publisher.publish(event.into()).await;

        info!("Tenant deleted successfully: {}", tenant_id);

        Ok(DeleteTenantResponse { success: true })
    }
}
