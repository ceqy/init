use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{CheckFeatureEnabledCommand, CheckFeatureEnabledResponse};
use crate::domain::entities::TenantId;
use crate::domain::repositories::FeatureFlagRepository;

/// 检查特性是否启用命令处理器
pub struct CheckFeatureEnabledHandler {
    feature_flag_repo: Arc<dyn FeatureFlagRepository>,
}

impl CheckFeatureEnabledHandler {
    pub fn new(feature_flag_repo: Arc<dyn FeatureFlagRepository>) -> Self {
        Self { feature_flag_repo }
    }

    pub async fn handle(
        &self,
        command: CheckFeatureEnabledCommand,
    ) -> AppResult<CheckFeatureEnabledResponse> {
        info!(
            "Handling CheckFeatureEnabledCommand for tenant: {}, feature: {}",
            command.tenant_id, command.feature_key
        );

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找特性开关
        let feature_flag = self
            .feature_flag_repo
            .find_by_tenant_and_key(&tenant_id, &command.feature_key)
            .await?;

        // 3. 返回结果
        match feature_flag {
            Some(flag) => Ok(CheckFeatureEnabledResponse {
                enabled: flag.enabled,
                config: Some(flag.config.to_string()),
            }),
            None => Ok(CheckFeatureEnabledResponse {
                enabled: false,
                config: None,
            }),
        }
    }
}
