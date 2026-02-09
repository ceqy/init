use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{
    ListTenantAdminsQuery, ListTenantAdminsResponse, TenantAdminDto,
};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantAdminRepository;

pub struct ListTenantAdminsHandler {
    admin_repo: Arc<dyn TenantAdminRepository>,
}

impl ListTenantAdminsHandler {
    pub fn new(admin_repo: Arc<dyn TenantAdminRepository>) -> Self {
        Self { admin_repo }
    }

    pub async fn handle(
        &self,
        query: ListTenantAdminsQuery,
    ) -> AppResult<ListTenantAdminsResponse> {
        info!(
            tenant_id = %query.tenant_id,
            page = query.page,
            page_size = query.page_size,
            "Handling ListTenantAdminsQuery"
        );

        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&query.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant_id: {}", e)))?,
        );

        let (admins, total_count) = self
            .admin_repo
            .list(Some(tenant_id), None, query.page, query.page_size)
            .await?;

        let items = admins
            .into_iter()
            .map(|admin| TenantAdminDto {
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
            .collect();

        Ok(ListTenantAdminsResponse { items, total_count })
    }
}
