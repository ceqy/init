use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{ListQuotasQuery, ListQuotasResponse, QuotaDto};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantQuotaRepository;

/// 列表查询配额查询处理器
pub struct ListQuotasHandler {
    quota_repo: Arc<dyn TenantQuotaRepository>,
}

impl ListQuotasHandler {
    pub fn new(quota_repo: Arc<dyn TenantQuotaRepository>) -> Self {
        Self { quota_repo }
    }

    pub async fn handle(&self, query: ListQuotasQuery) -> AppResult<ListQuotasResponse> {
        info!("Handling ListQuotasQuery for tenant: {}", query.tenant_id);

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&query.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查询配额列表
        let quotas = self.quota_repo.find_by_tenant_id(&tenant_id).await?;

        // 3. 转换为 DTO
        let items = quotas
            .into_iter()
            .map(|quota| {
                QuotaDto {
                    id: quota.id.to_string(),
                    tenant_id: quota.tenant_id.to_string(),
                    quota_key: quota.quota_key,
                    limit_value: quota.limit_value,
                    current_usage: quota.current_usage,
                    reset_period: quota.reset_period.map(|p| p.to_string()),
                    last_reset_at: quota.last_reset_at,
                    created_at: quota.audit_info.created_at,
                    updated_at: quota.audit_info.updated_at,
                }
            })
            .collect();

        Ok(ListQuotasResponse { items })
    }
}
