use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{UpdateQuotaCommand, UpdateQuotaResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;

/// 更新配额命令处理器
pub struct UpdateQuotaHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
}

impl UpdateQuotaHandler {
    pub fn new(uow_factory: Arc<dyn UnitOfWorkFactory>) -> Self {
        Self { uow_factory }
    }

    pub async fn handle(&self, command: UpdateQuotaCommand) -> AppResult<UpdateQuotaResponse> {
        info!(
            "Handling UpdateQuotaCommand for tenant: {}, resource: {}",
            command.tenant_id, command.resource_type
        );

        // 1. 验证增量
        if command.amount < 0 {
            return Err(AppError::validation("Amount cannot be negative"));
        }

        // 2. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 3. 原子递增使用量（避免 TOCTOU 竞态条件）
        let uow = self.uow_factory.begin().await?;

        let quota = uow
            .quotas()
            .atomic_increment(&tenant_id, &command.resource_type, command.amount)
            .await?;

        uow.commit().await?;

        info!("Quota updated atomically: {}, new usage: {}", quota.id, quota.current_usage);

        Ok(UpdateQuotaResponse {
            success: true,
            new_usage: quota.current_usage,
        })
    }
}
