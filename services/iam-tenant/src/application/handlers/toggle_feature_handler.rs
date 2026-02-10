use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{ToggleFeatureCommand, ToggleFeatureResponse};
use crate::domain::entities::{FeatureFlag, TenantId};
use crate::domain::unit_of_work::UnitOfWorkFactory;

/// 切换功能开关命令处理器
pub struct ToggleFeatureHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
}

impl ToggleFeatureHandler {
    pub fn new(uow_factory: Arc<dyn UnitOfWorkFactory>) -> Self {
        Self { uow_factory }
    }

    pub async fn handle(&self, command: ToggleFeatureCommand) -> AppResult<ToggleFeatureResponse> {
        info!(
            "Handling ToggleFeatureCommand for tenant: {}, feature: {}",
            command.tenant_id, command.feature_key
        );

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 开启事务
        let uow = self.uow_factory.begin().await?;

        // 3. 查找或创建功能开关
        let feature = uow
            .feature_flags()
            .find_by_tenant_and_key(&tenant_id, &command.feature_key)
            .await?;

        match feature {
            Some(mut f) => {
                // 更新现有功能开关 - 设置为指定状态
                if f.enabled != command.enabled {
                    f.toggle()?;
                }
                uow.feature_flags().update(&f).await?;
                info!("Feature flag updated: {}", f.id);
            }
            None => {
                // 创建新功能开关
                let new_feature = FeatureFlag::new(tenant_id, command.feature_key, command.enabled)?;
                uow.feature_flags().save(&new_feature).await?;
                info!("Feature flag created: {}", new_feature.id);
            }
        }

        // 4. 提交事务
        uow.commit().await?;

        Ok(ToggleFeatureResponse { success: true })
    }
}
