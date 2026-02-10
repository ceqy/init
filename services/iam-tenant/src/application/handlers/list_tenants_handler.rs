use std::str::FromStr;
use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{ListTenantsQuery, ListTenantsResponse, TenantDto};
use crate::domain::entities::TenantStatus;
use crate::domain::repositories::TenantRepository;

/// 列表查询租户查询处理器
pub struct ListTenantsHandler {
    tenant_repo: Arc<dyn TenantRepository>,
}

impl ListTenantsHandler {
    pub fn new(tenant_repo: Arc<dyn TenantRepository>) -> Self {
        Self { tenant_repo }
    }

    pub async fn handle(&self, query: ListTenantsQuery) -> AppResult<ListTenantsResponse> {
        info!("Handling ListTenantsQuery: page={}, page_size={}", query.page, query.page_size);

        let limit = query.page_size as i64;
        let offset = ((query.page - 1) * query.page_size) as i64;

        // 根据过滤条件选择查询方式
        let (tenants, total_count) = match (&query.status, &query.region_id) {
            (Some(status_str), _) => {
                let status = TenantStatus::from_str(status_str)
                    .map_err(|e| AppError::validation(format!("Invalid status: {}", e)))?;
                let tenants = self.tenant_repo.find_by_status(status.clone(), limit, offset).await?;
                let count = self.tenant_repo.count_by_status(status).await?;
                (tenants, count)
            }
            (None, Some(region_str)) => {
                let region_id = Uuid::parse_str(region_str)
                    .map_err(|e| AppError::validation(format!("Invalid region_id: {}", e)))?;
                let tenants = self.tenant_repo.find_by_region(region_id, limit, offset).await?;
                // Repository 没有 count_by_region，用返回数量 + offset 估算
                let count = (tenants.len() as i64) + offset;
                (tenants, count)
            }
            (None, None) => {
                let tenants = self.tenant_repo.list(limit, offset).await?;
                let count = self.tenant_repo.count().await?;
                (tenants, count)
            }
        };

        let items = tenants
            .into_iter()
            .map(|tenant| TenantDto {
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
            .collect();

        Ok(ListTenantsResponse { items, total_count })
    }
}
