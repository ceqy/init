use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{SuspendTenantCommand, SuspendTenantResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 暂停租户命令处理器
pub struct SuspendTenantHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl SuspendTenantHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(
        &self,
        command: SuspendTenantCommand,
    ) -> AppResult<SuspendTenantResponse> {
        info!("Handling SuspendTenantCommand: {}", command.id);

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 开始事务
        let uow = self.uow_factory.begin().await?;

        // 3. 查找租户
        let mut tenant = uow
            .tenants()
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        // 4. 暂停租户
        let event = tenant.suspend(command.reason.unwrap_or_else(|| "Manual suspension".to_string()))?;

        // 5. 保存更新
        uow.tenants().update(&tenant).await?;

        // 6. 提交事务
        uow.commit().await?;

        // 7. 事务提交后发布事件
        self.event_publisher.publish(event.into()).await;

        info!("Tenant suspended successfully: {}", tenant.id);

        Ok(SuspendTenantResponse { success: true })
    }
}
