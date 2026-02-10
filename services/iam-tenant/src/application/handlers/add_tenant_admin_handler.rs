use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{AddTenantAdminCommand, AddTenantAdminResponse};
use crate::domain::entities::{AdminRole, TenantAdmin, TenantId};
use crate::domain::unit_of_work::UnitOfWorkFactory;

pub struct AddTenantAdminHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
}

impl AddTenantAdminHandler {
    pub fn new(uow_factory: Arc<dyn UnitOfWorkFactory>) -> Self {
        Self { uow_factory }
    }

    pub async fn handle(&self, command: AddTenantAdminCommand) -> AppResult<AddTenantAdminResponse> {
        info!(
            tenant_id = %command.tenant_id,
            user_id = %command.user_id,
            role = %command.role,
            "Handling AddTenantAdminCommand"
        );

        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant_id: {}", e)))?,
        );

        let user_id = Uuid::parse_str(&command.user_id)
            .map_err(|e| AppError::validation(format!("Invalid user_id: {}", e)))?;

        // 开启事务
        let uow = self.uow_factory.begin().await?;

        // Check if already an admin
        let existing = uow
            .tenant_admins()
            .find_by_tenant_and_user(&tenant_id, &common::UserId(user_id))
            .await?;
        if existing.is_some() {
            uow.rollback().await?;
            return Err(AppError::conflict("User is already an admin of this tenant"));
        }

        let role: AdminRole = command
            .role
            .parse()
            .map_err(|_| AppError::validation(format!("Invalid role: {}", command.role)))?;

        let invited_by = command
            .invited_by
            .as_deref()
            .map(|s| Uuid::parse_str(s))
            .transpose()
            .map_err(|e| AppError::validation(format!("Invalid invited_by: {}", e)))?;

        let admin = TenantAdmin::new(tenant_id, user_id, role, invited_by)
            .map_err(|e| AppError::validation(e.to_string()))?;

        uow.tenant_admins().save(&admin).await?;

        uow.commit().await?;

        info!(admin_id = %admin.id, "TenantAdmin created");

        Ok(AddTenantAdminResponse {
            id: admin.id.to_string(),
        })
    }
}
