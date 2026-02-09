//! PostgreSQL 事件存储
//!
//! 将租户领域事件持久化到 PostgreSQL 数据库

use async_trait::async_trait;
use sqlx::PgPool;

use super::event_publisher::{EventPublisher, TenantDomainEvent};
use crate::domain::events::{
    FeatureFlagEvent, QuotaEvent, SubscriptionEvent, TenantConfigEvent, TenantEvent,
};

/// PostgreSQL 事件存储
pub struct PostgresEventStore {
    pool: PgPool,
}

impl PostgresEventStore {
    /// 创建新的事件存储实例
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// 从事件中提取 tenant_id
    ///
    /// 对于 TenantEvent，aggregate_id 本身就是 tenant_id；
    /// 对于其他事件类型，从 tenant_id 字段提取。
    fn extract_tenant_id(event: &TenantDomainEvent) -> String {
        match event {
            TenantDomainEvent::Tenant(e) => match e {
                TenantEvent::Created { id, .. }
                | TenantEvent::Activated { id, .. }
                | TenantEvent::TrialStarted { id, .. }
                | TenantEvent::Suspended { id, .. }
                | TenantEvent::Resumed { id, .. }
                | TenantEvent::PaymentOverdue { id, .. }
                | TenantEvent::OffboardingStarted { id, .. }
                | TenantEvent::Archived { id, .. }
                | TenantEvent::Deleted { id, .. }
                | TenantEvent::Updated { id, .. }
                | TenantEvent::DomainUpdated { id, .. }
                | TenantEvent::RegionMigrated { id, .. } => id.clone(),
            },
            TenantDomainEvent::Subscription(e) => match e {
                SubscriptionEvent::Created { tenant_id, .. }
                | SubscriptionEvent::PlanUpgraded { tenant_id, .. }
                | SubscriptionEvent::PlanDowngraded { tenant_id, .. }
                | SubscriptionEvent::Renewed { tenant_id, .. }
                | SubscriptionEvent::PaymentFailed { tenant_id, .. }
                | SubscriptionEvent::PaymentSucceeded { tenant_id, .. }
                | SubscriptionEvent::Canceled { tenant_id, .. } => tenant_id.clone(),
            },
            TenantDomainEvent::Quota(e) => match e {
                QuotaEvent::Created { tenant_id, .. }
                | QuotaEvent::Updated { tenant_id, .. }
                | QuotaEvent::Warning { tenant_id, .. }
                | QuotaEvent::Critical { tenant_id, .. }
                | QuotaEvent::Exceeded { tenant_id, .. }
                | QuotaEvent::Reset { tenant_id, .. }
                | QuotaEvent::LimitUpdated { tenant_id, .. } => tenant_id.clone(),
            },
            TenantDomainEvent::FeatureFlag(e) => match e {
                FeatureFlagEvent::Created { tenant_id, .. }
                | FeatureFlagEvent::Enabled { tenant_id, .. }
                | FeatureFlagEvent::Disabled { tenant_id, .. }
                | FeatureFlagEvent::ConfigUpdated { tenant_id, .. } => tenant_id.clone(),
            },
            TenantDomainEvent::Config(e) => match e {
                TenantConfigEvent::Created { tenant_id, .. }
                | TenantConfigEvent::Updated { tenant_id, .. } => tenant_id.clone(),
            },
        }
    }
}

#[async_trait]
impl EventPublisher for PostgresEventStore {
    async fn publish(&self, event: TenantDomainEvent) {
        let event_type = event.event_type();
        let aggregate_type = event.aggregate_type();
        let aggregate_id = event.aggregate_id();
        let tenant_id_str = Self::extract_tenant_id(&event);

        let tenant_id = match uuid::Uuid::parse_str(&tenant_id_str) {
            Ok(id) => id,
            Err(e) => {
                tracing::error!(
                    error = %e,
                    tenant_id = %tenant_id_str,
                    "Failed to parse tenant_id as UUID"
                );
                return;
            }
        };

        // 序列化事件为 JSON
        let payload = match serde_json::to_value(&event) {
            Ok(v) => v,
            Err(e) => {
                tracing::error!(error = %e, "Failed to serialize event");
                return;
            }
        };

        // 插入数据库
        let result = sqlx::query(
            r#"
            INSERT INTO domain_events (event_type, aggregate_type, aggregate_id, tenant_id, payload, created_at)
            VALUES ($1, $2, $3, $4, $5, NOW())
            "#,
        )
        .bind(event_type)
        .bind(aggregate_type)
        .bind(&aggregate_id)
        .bind(tenant_id)
        .bind(&payload)
        .execute(&self.pool)
        .await;

        match result {
            Ok(_) => {
                tracing::info!(
                    event_type = event_type,
                    aggregate_type = aggregate_type,
                    aggregate_id = %aggregate_id,
                    "Domain event persisted"
                );
            }
            Err(e) => {
                tracing::error!(
                    error = %e,
                    event_type = event_type,
                    "Failed to persist domain event"
                );
            }
        }
    }
}
