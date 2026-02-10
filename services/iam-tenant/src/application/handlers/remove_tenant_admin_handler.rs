use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{RemoveTenantAdminCommand, RemoveTenantAdminResponse};
use crate::domain::entities::TenantId;
use crate::domain::unit_of_work::UnitOfWorkFactory;

pub struct RemoveTenantAdminHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
}

impl RemoveTenantAdminHandler {
    pub fn new(uow_factory: Arc<dyn UnitOfWorkFactory>) -> Self {
        Self { uow_factory }
    }

    pub async fn handle(
        &self,
        command: RemoveTenantAdminCommand,
    ) -> AppResult<RemoveTenantAdminResponse> {
        info!(
            tenant_id = %command.tenant_id,
            user_id = %command.user_id,
            "Handling RemoveTenantAdminCommand"
        );

        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant_id: {}", e)))?,
        );

        let user_id = common::UserId(
            Uuid::parse_str(&command.user_id)
                .map_err(|e| AppError::validation(format!("Invalid user_id: {}", e)))?,
        );

        // 开启事务
        let uow = self.uow_factory.begin().await?;

        let admin = uow
            .tenant_admins()
            .find_by_tenant_and_user(&tenant_id, &user_id)
            .await?
            .ok_or_else(|| AppError::not_found("TenantAdmin not found"))?;

        // Cannot remove the owner
        if admin.is_owner() {
            uow.rollback().await?;
            return Err(AppError::validation(
                "Cannot remove the owner. Transfer ownership first.",
            ));
        }

        uow.tenant_admins().delete(&admin.id).await?;

        uow.commit().await?;

        info!(admin_id = %admin.id, "TenantAdmin removed");

        Ok(RemoveTenantAdminResponse { success: true })
    }
}
