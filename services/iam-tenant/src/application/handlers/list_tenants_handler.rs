use std::sync::Arc;

use errors::AppResult;
use tracing::info;

use crate::application::queries::{ListTenantsQuery, ListTenantsResponse, TenantDto};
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

        // 1. 计算 offset
        let limit = query.page_size as i64;
        let offset = ((query.page - 1) * query.page_size) as i64;

        // 2. 查询租户列表
        let tenants = self
            .tenant_repo
            .list(limit, offset)
            .await?;

        // 3. 获取总数
        let total_count = self.tenant_repo.count().await?;

        // 4. 转换为 DTO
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
