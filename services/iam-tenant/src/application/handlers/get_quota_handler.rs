use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{GetQuotaQuery, QuotaDto};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantQuotaRepository;

/// 获取配额查询处理器
pub struct GetQuotaHandler {
    quota_repo: Arc<dyn TenantQuotaRepository>,
}

impl GetQuotaHandler {
    pub fn new(quota_repo: Arc<dyn TenantQuotaRepository>) -> Self {
        Self { quota_repo }
    }

    pub async fn handle(&self, query: GetQuotaQuery) -> AppResult<QuotaDto> {
        info!(
            "Handling GetQuotaQuery for tenant: {}, resource: {}",
            query.tenant_id, query.resource_type
        );

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&query.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找配额
        let quota = self
            .quota_repo
            .find_by_tenant_and_resource(&tenant_id, &query.resource_type)
            .await?
            .ok_or_else(|| AppError::not_found("Quota not found"))?;

        // 3. 计算剩余配额和使用率
        let _remaining = quota.limit_value - quota.current_usage;
        let _usage_percentage = if quota.limit_value > 0 {
            (quota.current_usage as f64 / quota.limit_value as f64) * 100.0
        } else {
            0.0
        };

        // 4. 转换为 DTO
        Ok(QuotaDto {
            id: quota.id.to_string(),
            tenant_id: quota.tenant_id.to_string(),
            quota_key: quota.quota_key,
            limit_value: quota.limit_value,
            current_usage: quota.current_usage,
            reset_period: quota.reset_period.map(|p| p.to_string()),
            last_reset_at: quota.last_reset_at,
            created_at: quota.audit_info.created_at,
            updated_at: quota.audit_info.updated_at,
        })
    }
}
