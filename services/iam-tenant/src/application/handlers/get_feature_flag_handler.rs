use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::queries::{FeatureFlagDto, GetFeatureFlagQuery};
use crate::domain::entities::TenantId;
use crate::domain::repositories::FeatureFlagRepository;

/// 获取功能开关查询处理器
pub struct GetFeatureFlagHandler {
    feature_repo: Arc<dyn FeatureFlagRepository>,
}

impl GetFeatureFlagHandler {
    pub fn new(feature_repo: Arc<dyn FeatureFlagRepository>) -> Self {
        Self { feature_repo }
    }

    pub async fn handle(&self, query: GetFeatureFlagQuery) -> AppResult<FeatureFlagDto> {
        info!(
            "Handling GetFeatureFlagQuery for tenant: {}, feature: {}",
            query.tenant_id, query.feature_key
        );

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&query.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找功能开关
        let feature = self
            .feature_repo
            .find_by_tenant_and_key(&tenant_id, &query.feature_key)
            .await?
            .ok_or_else(|| AppError::not_found("Feature flag not found"))?;

        // 3. 转换为 DTO
        Ok(FeatureFlagDto {
            id: feature.id.to_string(),
            tenant_id: feature.tenant_id.to_string(),
            feature_key: feature.feature_key,
            enabled: feature.enabled,
            config: Some(feature.config.to_string()),
            created_at: feature.audit_info.created_at,
            updated_at: feature.audit_info.updated_at,
        })
    }
}
