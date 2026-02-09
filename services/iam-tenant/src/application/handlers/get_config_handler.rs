use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{ConfigDto, GetConfigQuery};
use crate::domain::entities::TenantId;
use crate::domain::repositories::TenantConfigRepository;

/// 获取配置查询处理器
pub struct GetConfigHandler {
    config_repo: Arc<dyn TenantConfigRepository>,
}

impl GetConfigHandler {
    pub fn new(config_repo: Arc<dyn TenantConfigRepository>) -> Self {
        Self { config_repo }
    }

    pub async fn handle(&self, query: GetConfigQuery) -> AppResult<ConfigDto> {
        info!(
            "Handling GetConfigQuery for tenant: {}, type: {}",
            query.tenant_id, query.config_type
        );

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&query.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找配置
        let config = self
            .config_repo
            .find_by_tenant_and_key(&tenant_id, &query.config_type)
            .await?
            .ok_or_else(|| AppError::not_found("Config not found"))?;

        // 3. 转换为 DTO
        Ok(ConfigDto {
            id: config.id.to_string(),
            tenant_id: config.tenant_id.to_string(),
            config_type: config.config_type.to_string(),
            config_data: config.config_data.to_string(),
            created_at: config.audit_info.created_at,
            updated_at: config.audit_info.updated_at,
        })
    }
}
