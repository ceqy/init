use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{CheckQuotaCommand, CheckQuotaResponse};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantQuotaRepository;

/// 检查配额命令处理器
pub struct CheckQuotaHandler {
    quota_repo: Arc<dyn TenantQuotaRepository>,
}

impl CheckQuotaHandler {
    pub fn new(quota_repo: Arc<dyn TenantQuotaRepository>) -> Self {
        Self { quota_repo }
    }

    pub async fn handle(&self, command: CheckQuotaCommand) -> AppResult<CheckQuotaResponse> {
        info!(
            "Handling CheckQuotaCommand for tenant: {}, resource: {}",
            command.tenant_id, command.resource_type
        );

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找配额
        let quota = self
            .quota_repo
            .find_by_tenant_and_resource(&tenant_id, &command.resource_type)
            .await?
            .ok_or_else(|| AppError::not_found("Quota not found for this resource type"))?;

        // 3. 检查是否允许
        let allowed = quota.can_consume(command.requested_amount);
        let remaining = quota.available();

        info!(
            "Quota check result: allowed={}, remaining={}",
            allowed, remaining
        );

        Ok(CheckQuotaResponse {
            allowed,
            current_usage: quota.current_usage,
            quota_limit: quota.limit_value,
            remaining,
        })
    }
}
