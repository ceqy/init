use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{GetTenantQuery, TenantDto};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantRepository;

/// 获取租户查询处理器
pub struct GetTenantHandler {
    tenant_repo: Arc<dyn TenantRepository>,
}

impl GetTenantHandler {
    pub fn new(tenant_repo: Arc<dyn TenantRepository>) -> Self {
        Self { tenant_repo }
    }

    pub async fn handle(&self, query: GetTenantQuery) -> AppResult<TenantDto> {
        info!("Handling GetTenantQuery: {}", query.id);

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&query.id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找租户
        let tenant = self
            .tenant_repo
            .find_by_id(&tenant_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tenant not found"))?;

        // 3. 转换为 DTO
        Ok(TenantDto {
            id: tenant.id.to_string(),
            name: tenant.name,
            slug: tenant.slug.to_string(),
            domain: tenant.domain.map(|d| d.to_string()),
            description: tenant.description,
            logo_url: None,
            website: None,
            contact_email: Some(tenant.email.to_string()),
            contact_phone: tenant.phone,
            parent_tenant_id: tenant.parent_tenant_id.map(|id| id.to_string()),
            hierarchy_level: tenant.hierarchy_level,
            region_id: tenant.region_id.to_string(),
            isolation_level: tenant.isolation_level.to_string(),
            status: tenant.status.to_string(),
            trial_start_date: tenant.trial_start_date,
            trial_end_date: tenant.trial_end_date,
            created_at: tenant.audit_info.created_at,
            updated_at: tenant.audit_info.updated_at,
            created_by: tenant.audit_info.created_by.map(|id| id.to_string()),
            updated_by: tenant.audit_info.updated_by.map(|id| id.to_string()),
        })
    }
}
