use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{GetTenantAdminQuery, TenantAdminDto};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantAdminRepository;

pub struct GetTenantAdminHandler {
    admin_repo: Arc<dyn TenantAdminRepository>,
}

impl GetTenantAdminHandler {
    pub fn new(admin_repo: Arc<dyn TenantAdminRepository>) -> Self {
        Self { admin_repo }
    }

    pub async fn handle(&self, query: GetTenantAdminQuery) -> AppResult<TenantAdminDto> {
        info!(
            tenant_id = %query.tenant_id,
            user_id = %query.user_id,
            "Handling GetTenantAdminQuery"
        );

        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&query.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant_id: {}", e)))?,
        );

        let user_id = common::UserId(
            Uuid::parse_str(&query.user_id)
                .map_err(|e| AppError::validation(format!("Invalid user_id: {}", e)))?,
        );

        let admin = self
            .admin_repo
            .find_by_tenant_and_user(&tenant_id, &user_id)
            .await?
            .ok_or_else(|| AppError::not_found("TenantAdmin not found"))?;

        Ok(TenantAdminDto {
            id: admin.id.to_string(),
            tenant_id: admin.tenant_id.to_string(),
            user_id: admin.user_id.to_string(),
            role: admin.role.to_string(),
            invited_by: admin.invited_by.map(|id| id.to_string()),
            invited_at: admin.invited_at,
            is_active: admin.is_active,
            created_at: admin.audit_info.created_at,
            updated_at: admin.audit_info.updated_at,
        })
    }
}
