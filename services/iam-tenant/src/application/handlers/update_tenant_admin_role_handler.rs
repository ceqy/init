use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{UpdateTenantAdminRoleCommand, UpdateTenantAdminRoleResponse};
use crate::domain::entities::{AdminRole, TenantId};
use crate::domain::unit_of_work::UnitOfWorkFactory;

pub struct UpdateTenantAdminRoleHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
}

impl UpdateTenantAdminRoleHandler {
    pub fn new(uow_factory: Arc<dyn UnitOfWorkFactory>) -> Self {
        Self { uow_factory }
    }

    pub async fn handle(
        &self,
        command: UpdateTenantAdminRoleCommand,
    ) -> AppResult<UpdateTenantAdminRoleResponse> {
        info!(
            tenant_id = %command.tenant_id,
            user_id = %command.user_id,
            new_role = %command.new_role,
            "Handling UpdateTenantAdminRoleCommand"
        );

        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant_id: {}", e)))?,
        );

        let user_id = common::UserId(
            Uuid::parse_str(&command.user_id)
                .map_err(|e| AppError::validation(format!("Invalid user_id: {}", e)))?,
        );

        let new_role: AdminRole = command
            .new_role
            .parse()
            .map_err(|_| AppError::validation(format!("Invalid role: {}", command.new_role)))?;

        // 开启事务
        let uow = self.uow_factory.begin().await?;

        let mut admin = uow
            .tenant_admins()
            .find_by_tenant_and_user(&tenant_id, &user_id)
            .await?
            .ok_or_else(|| AppError::not_found("TenantAdmin not found"))?;

        admin
            .change_role(new_role)
            .map_err(|e| AppError::validation(e.to_string()))?;

        uow.tenant_admins().update(&admin).await?;

        uow.commit().await?;

        info!(admin_id = %admin.id, "TenantAdmin role updated");

        Ok(UpdateTenantAdminRoleResponse { success: true })
    }
}
