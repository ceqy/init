use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{CreateSubscriptionCommand, CreateSubscriptionResponse};
use crate::domain::entities::{Subscription, TenantId};
use crate::domain::unit_of_work::UnitOfWorkFactory;

/// 创建订阅命令处理器
pub struct CreateSubscriptionHandler {
    uow_factory: Arc<dyn UnitOfWorkFactory>,
}

impl CreateSubscriptionHandler {
    pub fn new(uow_factory: Arc<dyn UnitOfWorkFactory>) -> Self {
        Self { uow_factory }
    }

    pub async fn handle(
        &self,
        command: CreateSubscriptionCommand,
    ) -> AppResult<CreateSubscriptionResponse> {
        info!("Handling CreateSubscriptionCommand for tenant: {}", command.tenant_id);

        // 1. 解析租户 ID
        let tenant_id = TenantId::from_uuid(
            Uuid::parse_str(&command.tenant_id)
                .map_err(|e| AppError::validation(format!("Invalid tenant ID: {}", e)))?,
        );

        // 2. 开启事务
        let uow = self.uow_factory.begin().await?;

        // 3. 验证租户是否存在
        if !uow.tenants().exists(&tenant_id).await? {
            uow.rollback().await?;
            return Err(AppError::not_found("Tenant not found"));
        }

        // 4. 创建订阅实体
        use crate::domain::entities::{SubscriptionPlan, BillingCycle};
        use std::str::FromStr;

        let plan_id = SubscriptionPlan::from_str(&command.plan_type)
            .map_err(|e| AppError::validation(format!("Invalid plan type: {}", e)))?;

        let billing_cycle = BillingCycle::from_str(&command.billing_cycle.unwrap_or_else(|| "Monthly".to_string()))
            .map_err(|e| AppError::validation(format!("Invalid billing cycle: {}", e)))?;

        let subscription = Subscription::new(
            tenant_id,
            plan_id,
            billing_cycle,
        )?;

        // 5. 保存订阅
        uow.subscriptions().save(&subscription).await?;

        // 6. 提交事务
        uow.commit().await?;

        info!("Subscription created successfully: {}", subscription.id);

        Ok(CreateSubscriptionResponse {
            id: subscription.id.to_string(),
        })
    }
}
