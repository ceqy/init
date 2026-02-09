use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;

use crate::application::commands::{CreateTenantCommand, CreateTenantResponse};
use crate::domain::entities::{IsolationLevel, Tenant};
use crate::domain::events::TenantEvent;
use crate::domain::repositories::TenantRepository;
use crate::infrastructure::events::EventPublisher;

/// 创建租户命令处理器
pub struct CreateTenantHandler {
    tenant_repo: Arc<dyn TenantRepository>,
    event_publisher: Arc<dyn EventPublisher>,
}

impl CreateTenantHandler {
    pub fn new(
        tenant_repo: Arc<dyn TenantRepository>,
        event_publisher: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            tenant_repo,
            event_publisher,
        }
    }

    pub async fn handle(&self, command: CreateTenantCommand) -> AppResult<CreateTenantResponse> {
        info!("Handling CreateTenantCommand: {}", command.name);

        // 1. 验证 slug 是否已存在
        if self.tenant_repo.slug_exists(&command.slug).await? {
            return Err(AppError::conflict(format!(
                "Tenant slug '{}' already exists",
                command.slug
            )));
        }

        // 2. 解析隔离级别
        let isolation_level = match command.isolation_level.as_deref() {
            Some("DEDICATED_SCHEMA") => IsolationLevel::DedicatedSchema,
            Some("DEDICATED_INSTANCE") => IsolationLevel::DedicatedInstance,
            _ => IsolationLevel::Shared,
        };

        // 3. 创建租户实体
        let email = command.email.unwrap_or_else(|| format!("admin@{}.com", command.slug));

        let tenant = if command.parent_tenant_id.is_some() {
            Tenant::new_enterprise(
                command.slug,
                command.name,
                email,
                command.region_id,
                isolation_level,
                command.parent_tenant_id.map(|id| id.parse().ok()).flatten().map(|uuid| crate::domain::entities::TenantId::from_uuid(uuid)),
            )?
        } else {
            Tenant::new_self_service(
                command.slug,
                command.name,
                email,
                command.region_id,
            )?
        };

        // 3. 保存租户
        self.tenant_repo.save(&tenant).await?;

        // 4. 发布事件
        let event = TenantEvent::Created {
            id: tenant.id.to_string(),
            slug: tenant.slug.clone(),
            name: tenant.name.clone(),
            email: tenant.email.clone(),
            region_id: tenant.region_id.to_string(),
        };
        self.event_publisher.publish(event.into()).await;

        info!("Tenant created successfully: {}", tenant.id);

        Ok(CreateTenantResponse {
            id: tenant.id.to_string(),
        })
    }
}
