use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{UpdateConfigCommand, UpdateConfigResponse};
use crate::domain::entities::{TenantConfig, TenantId};
use crate::domain::unit_of_work::UnitOfWorkFactory;

/// 更新配置命令处理器
pub struct UpdateConfigHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
}

impl UpdateConfigHandler {
    pub fn new(uow_factory: Arc<dyn UnitOfWorkFactory>) -> Self {
        Self { uow_factory }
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

        // 2. 开启事务
        let uow = self.uow_factory.begin().await?;

        // 3. 查找或创建配置
        let config = uow
            .configs()
            .find_by_tenant_and_key(&tenant_id, &command.config_type)
            .await?;

        match config {
            Some(mut c) => {
                // 更新现有配置
                c.update(command.config_value)?;
                uow.configs().update(&c).await?;
                info!("Config updated: {}", c.id);
            }
            None => {
                // 创建新配置
                let config_type = command.config_type.parse()
                    .map_err(|e| AppError::validation(format!("Invalid config type: {}", e)))?;
                let new_config =
                    TenantConfig::new(tenant_id, config_type, command.config_value)?;
                uow.configs().save(&new_config).await?;
                info!("Config created: {}", new_config.id);
            }
        }

        // 4. 提交事务
        uow.commit().await?;

        Ok(UpdateConfigResponse { success: true })
    }
}
