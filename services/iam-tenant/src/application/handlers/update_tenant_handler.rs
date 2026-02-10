use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;

use crate::application::commands::{UpdateTenantCommand, UpdateTenantResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 更新租户命令处理器
pub struct UpdateTenantHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl UpdateTenantHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: UpdateTenantCommand) -> AppResult<UpdateTenantResponse> {
        info!("Handling UpdateTenantCommand: {}", command.id);

        // 1. 解析租户 ID
        let tenant_id = command.id.parse::<uuid::Uuid>()
            .map_err(|_| AppError::validation("Invalid tenant ID"))?;
        let tenant_id = TenantId::from_uuid(tenant_id);

        // 2. 开始事务
        let uow = self.uow_factory.begin().await?;

        // 3. 查找租户
        let mut tenant = uow
            .tenants()
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        // 4. 更新租户信息
        let event = tenant.update_info(command.name, command.description, command.phone)?;

        // 5. 保存更新
        uow.tenants().update(&tenant).await?;

        // 6. 提交事务
        uow.commit().await?;

        // 7. 事务提交后发布事件
        self.event_publisher.publish(event.into()).await;

        info!("Tenant updated successfully: {}", tenant.id);

        Ok(UpdateTenantResponse { success: true })
    }
}
