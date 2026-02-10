use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{ToggleFeatureCommand, ToggleFeatureResponse};
use crate::domain::entities::{FeatureFlag, TenantId};
use crate::domain::events::FeatureFlagEvent;
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::infrastructure::events::EventPublisher;

/// 切换功能开关命令处理器
pub struct ToggleFeatureHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl ToggleFeatureHandler {
    pub fn new(
        uow_factory: Arc<dyn UnitOfWorkFactory>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            uow_factory,
            event_publisher,
        }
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

        let event = match feature {
            Some(mut f) => {
                // 更新现有功能开关 - 设置为指定状态
                if f.enabled != command.enabled {
                    let event = f.toggle()?;
                    uow.feature_flags().update(&f).await?;
                    info!("Feature flag updated: {}", f.id);
                    Some(event)
                } else {
                    uow.feature_flags().update(&f).await?;
                    info!("Feature flag unchanged: {}", f.id);
                    None
                }
            }
            None => {
                // 创建新功能开关
                let new_feature = FeatureFlag::new(tenant_id.clone(), command.feature_key.clone(), command.enabled)?;
                let event = if command.enabled {
                    FeatureFlagEvent::Enabled {
                        id: new_feature.id.to_string(),
                        tenant_id: tenant_id.to_string(),
                        feature_key: command.feature_key.clone(),
                    }
                } else {
                    FeatureFlagEvent::Disabled {
                        id: new_feature.id.to_string(),
                        tenant_id: tenant_id.to_string(),
                        feature_key: command.feature_key.clone(),
                    }
                };
                uow.feature_flags().save(&new_feature).await?;
                info!("Feature flag created: {}", new_feature.id);
                Some(event)
            }
        };

        // 4. 提交事务
        uow.commit().await?;

        if let Some(event) = event {
            self.event_publisher.publish(event.into()).await;
        }

        Ok(ToggleFeatureResponse { success: true })
    }
}
