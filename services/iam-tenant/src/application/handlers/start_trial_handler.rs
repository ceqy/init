use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{StartTrialCommand, StartTrialResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 开始试用命令处理器
pub struct StartTrialHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl StartTrialHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: StartTrialCommand) -> AppResult<StartTrialResponse> {
        info!("Handling StartTrialCommand: {}", command.id);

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

        // 4. 开始试用
        let event = tenant.start_trial(command.trial_days as i64)?;

        // 5. 保存租户
        uow.tenants().update(&tenant).await?;

        // 6. 提交事务
        uow.commit().await?;

        // 7. 事务提交后发布事件
        self.event_publisher.publish(event.into()).await;

        info!("Trial started successfully for tenant: {}", tenant_id);

        Ok(StartTrialResponse {
            trial_end_date: tenant.trial_end_date.unwrap(),
        })
    }
}
