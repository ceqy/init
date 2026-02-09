use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{UpdateConfigCommand, UpdateConfigResponse};
use crate::domain::entities::{TenantConfig, TenantId};
use crate::domain::repositories::TenantConfigRepository;

/// 更新配置命令处理器
pub struct UpdateConfigHandler {
    config_repo: Arc<dyn TenantConfigRepository>,
}

impl UpdateConfigHandler {
    pub fn new(config_repo: Arc<dyn TenantConfigRepository>) -> Self {
        Self { config_repo }
    }

    pub async fn handle(&self, command: UpdateConfigCommand) -> AppResult<UpdateConfigResponse> {
        info!(
            "Handling UpdateConfigCommand for tenant: {}, type: {}",
            command.tenant_id, command.config_type
        );

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 查找或创建配置
        let config = self
            .config_repo
            .find_by_tenant_and_key(&tenant_id, &command.config_type)
            .await?;

        match config {
            Some(mut c) => {
                // 更新现有配置
                c.update(command.config_value)?;
                self.config_repo.update(&c).await?;
                info!("Config updated: {}", c.id);
            }
            None => {
                // 创建新配置 - 需要解析 config_type
                let config_type = command.config_type.parse()
                    .map_err(|e| AppError::validation(format!("Invalid config type: {}", e)))?;
                let new_config =
                    TenantConfig::new(tenant_id, config_type, command.config_value)?;
                self.config_repo.save(&new_config).await?;
                info!("Config created: {}", new_config.id);
            }
        }

        Ok(UpdateConfigResponse { success: true })
    }
}
