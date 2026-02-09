use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{RemoveTenantAdminCommand, RemoveTenantAdminResponse};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantAdminRepository;

pub struct RemoveTenantAdminHandler {
    admin_repo: Arc<dyn TenantAdminRepository>,
}

impl RemoveTenantAdminHandler {
    pub fn new(admin_repo: Arc<dyn TenantAdminRepository>) -> Self {
        Self { admin_repo }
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

        let admin = self
            .admin_repo
            .find_by_tenant_and_user(&tenant_id, &user_id)
            .await?
            .ok_or_else(|| AppError::not_found("TenantAdmin not found"))?;

        // Cannot remove the owner
        if admin.is_owner() {
            return Err(AppError::validation(
                "Cannot remove the owner. Transfer ownership first.",
            ));
        }

        self.admin_repo.delete(&admin.id).await?;

        info!(admin_id = %admin.id, "TenantAdmin removed");

        Ok(RemoveTenantAdminResponse { success: true })
    }
}
