use std::sync::Arc;

use errors::{AppError, AppResult};
use tracing::info;
use uuid::Uuid;

use crate::application::commands::{CreateSubscriptionCommand, CreateSubscriptionResponse};
use crate::domain::entities::{Subscription, TenantId};
use crate::domain::repositories::{SubscriptionRepository, TenantRepository};

/// 创建订阅命令处理器
pub struct CreateSubscriptionHandler {
    subscription_repo: Arc<dyn SubscriptionRepository>,
    tenant_repo: Arc<dyn TenantRepository>,
}

impl CreateSubscriptionHandler {
    pub fn new(
        subscription_repo: Arc<dyn SubscriptionRepository>,
        tenant_repo: Arc<dyn TenantRepository>,
    ) -> Self {
        Self {
            subscription_repo,
            tenant_repo,
        }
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

        // 2. 验证租户是否存在
        if !self.tenant_repo.exists(&tenant_id).await? {
            return Err(AppError::not_found("Tenant not found"));
        }

        // 3. 创建订阅实体
        // 解析 plan_id 和 billing_cycle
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

        // 4. 保存订阅
        self.subscription_repo.save(&subscription).await?;

        info!("Subscription created successfully: {}", subscription.id);

        Ok(CreateSubscriptionResponse {
            id: subscription.id.to_string(),
        })
    }
}
