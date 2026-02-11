use async_trait::async_trait;
use common::AuditInfo;
use errors::{AppError, AppResult};
use sqlx::PgPool;
use std::str::FromStr;

use crate::domain::entities::{
    BillingCycle, Subscription, SubscriptionId, SubscriptionPlan, SubscriptionStatus, TenantId,
};
use crate::domain::repositories::SubscriptionRepository;

/// PostgreSQL Subscription 仓储实现
pub struct PostgresSubscriptionRepository {
    pool: PgPool,
}

impl PostgresSubscriptionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SubscriptionRepository for PostgresSubscriptionRepository {
    async fn find_by_id(&self, id: &SubscriptionId) -> AppResult<Option<Subscription>> {
        let row = sqlx::query_as::<_, SubscriptionRow>(
            r#"
            SELECT id, tenant_id, plan_id as plan, billing_cycle,
                   current_period_start, current_period_end,
                   stripe_customer_id, stripe_subscription_id,
                   status, cancel_at_period_end, canceled_at,
                   created_at, created_by, updated_at, updated_by
            FROM subscriptions
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find Subscription: {}", e)))?;

        Ok(row.and_then(|r| match r.try_into() {
            Ok(s) => Some(s),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert SubscriptionRow");
                None
            }
        }))
    }

    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Option<Subscription>> {
        let row = sqlx::query_as::<_, SubscriptionRow>(
            r#"
            SELECT id, tenant_id, plan_id as plan, billing_cycle,
                   current_period_start, current_period_end,
                   stripe_customer_id, stripe_subscription_id,
                   status, cancel_at_period_end, canceled_at,
                   created_at, created_by, updated_at, updated_by
            FROM subscriptions
            WHERE tenant_id = $1 AND status IN ('ACTIVE', 'TRIAL')
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(tenant_id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find Subscription by tenant: {}", e)))?;

        Ok(row.and_then(|r| match r.try_into() {
            Ok(s) => Some(s),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert SubscriptionRow");
                None
            }
        }))
    }

    async fn save(&self, subscription: &Subscription) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO subscriptions (
                id, tenant_id, plan_id, billing_cycle,
                current_period_start, current_period_end,
                stripe_customer_id, stripe_subscription_id,
                status, cancel_at_period_end, canceled_at,
                created_at, created_by, updated_at, updated_by
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            "#,
        )
        .bind(subscription.id.0)
        .bind(subscription.tenant_id.0)
        .bind(subscription.plan_id.to_string())
        .bind(subscription.billing_cycle.to_string())
        .bind(subscription.current_period_start)
        .bind(subscription.current_period_end)
        .bind(&subscription.stripe_customer_id)
        .bind(&subscription.stripe_subscription_id)
        .bind(subscription.status.to_string())
        .bind(subscription.cancel_at_period_end)
        .bind(subscription.canceled_at)
        .bind(subscription.audit_info.created_at)
        .bind(subscription.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(subscription.audit_info.updated_at)
        .bind(subscription.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to save Subscription: {}", e)))?;

        Ok(())
    }

    async fn update(&self, subscription: &Subscription) -> AppResult<()> {
        sqlx::query(
            r#"
            UPDATE subscriptions
            SET plan_id = $2, billing_cycle = $3,
                current_period_start = $4, current_period_end = $5,
                stripe_customer_id = $6, stripe_subscription_id = $7,
                status = $8, cancel_at_period_end = $9, canceled_at = $10,
                updated_at = $11, updated_by = $12
            WHERE id = $1
            "#,
        )
        .bind(subscription.id.0)
        .bind(subscription.plan_id.to_string())
        .bind(subscription.billing_cycle.to_string())
        .bind(subscription.current_period_start)
        .bind(subscription.current_period_end)
        .bind(&subscription.stripe_customer_id)
        .bind(&subscription.stripe_subscription_id)
        .bind(subscription.status.to_string())
        .bind(subscription.cancel_at_period_end)
        .bind(subscription.canceled_at)
        .bind(subscription.audit_info.updated_at)
        .bind(subscription.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to update Subscription: {}", e)))?;

        Ok(())
    }

    async fn delete(&self, id: &SubscriptionId) -> AppResult<()> {
        sqlx::query("DELETE FROM subscriptions WHERE id = $1")
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to delete Subscription: {}", e)))?;

        Ok(())
    }

    async fn exists(&self, id: &SubscriptionId) -> AppResult<bool> {
        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM subscriptions WHERE id = $1)")
                .bind(id.0)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::database(format!("Failed to check existence: {}", e)))?;

        Ok(result.0)
    }

    async fn find_expiring_soon(&self, days: i32) -> AppResult<Vec<Subscription>> {
        let rows = sqlx::query_as::<_, SubscriptionRow>(
            r#"
            SELECT id, tenant_id, plan_id as plan, billing_cycle,
                   current_period_start, current_period_end,
                   stripe_customer_id, stripe_subscription_id,
                   status, cancel_at_period_end, canceled_at,
                   created_at, created_by, updated_at, updated_by
            FROM subscriptions
            WHERE status = 'ACTIVE'
              AND current_period_end <= NOW() + INTERVAL '1 day' * $1
              AND current_period_end > NOW()
            ORDER BY current_period_end ASC
            "#,
        )
        .bind(days)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find expiring subscriptions: {}", e)))?;

        Ok(rows.into_iter().filter_map(|r| match r.try_into() {
            Ok(s) => Some(s),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert SubscriptionRow, skipping");
                None
            }
        }).collect())
    }

    async fn find_expired(&self) -> AppResult<Vec<Subscription>> {
        let rows = sqlx::query_as::<_, SubscriptionRow>(
            r#"
            SELECT id, tenant_id, plan_id as plan, billing_cycle,
                   current_period_start, current_period_end,
                   stripe_customer_id, stripe_subscription_id,
                   status, cancel_at_period_end, canceled_at,
                   created_at, created_by, updated_at, updated_by
            FROM subscriptions
            WHERE status = 'ACTIVE' AND current_period_end < NOW()
            ORDER BY current_period_end ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find expired subscriptions: {}", e)))?;

        Ok(rows.into_iter().filter_map(|r| match r.try_into() {
            Ok(s) => Some(s),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert SubscriptionRow, skipping");
                None
            }
        }).collect())
    }

    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        plan_type: Option<String>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<Subscription>, i64)> {
        let offset = (page - 1) * page_size;

        let mut query = String::from(
            r#"
            SELECT id, tenant_id, plan_id as plan, billing_cycle,
                   current_period_start, current_period_end,
                   stripe_customer_id, stripe_subscription_id,
                   status, cancel_at_period_end, canceled_at,
                   created_at, created_by, updated_at, updated_by
            FROM subscriptions
            WHERE 1=1
            "#,
        );

        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if plan_type.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND plan_id = ${}", bind_count));
        }

        query.push_str(&format!(
            " ORDER BY created_at DESC LIMIT ${} OFFSET ${}",
            bind_count + 1,
            bind_count + 2
        ));

        let mut q = sqlx::query_as::<_, SubscriptionRow>(&query);

        if let Some(ref tid) = tenant_id {
            q = q.bind(tid.0);
        }
        if let Some(pt) = &plan_type {
            q = q.bind(pt);
        }

        let rows = q
            .bind(page_size)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to list Subscriptions: {}", e)))?;

        let subscriptions: Vec<Subscription> = rows.into_iter().filter_map(|r| match r.try_into() {
            Ok(s) => Some(s),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert SubscriptionRow, skipping");
                None
            }
        }).collect();

        // 获取总数
        let mut count_query = String::from("SELECT COUNT(*) FROM subscriptions WHERE 1=1");
        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if plan_type.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND plan_id = ${}", bind_count));
        }

        let mut cq = sqlx::query_as::<_, (i64,)>(&count_query);
        if let Some(ref tid) = tenant_id {
            cq = cq.bind(tid.0);
        }
        if let Some(pt) = &plan_type {
            cq = cq.bind(pt);
        }

        let total: (i64,) = cq
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to count Subscriptions: {}", e)))?;

        Ok((subscriptions, total.0))
    }
}

// 数据库行映射
#[derive(sqlx::FromRow)]
struct SubscriptionRow {
    id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    plan: String,
    billing_cycle: String,
    current_period_start: chrono::DateTime<chrono::Utc>,
    current_period_end: chrono::DateTime<chrono::Utc>,
    stripe_customer_id: Option<String>,
    stripe_subscription_id: Option<String>,
    status: String,
    cancel_at_period_end: bool,
    canceled_at: Option<chrono::DateTime<chrono::Utc>>,
    created_at: chrono::DateTime<chrono::Utc>,
    created_by: Option<uuid::Uuid>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<uuid::Uuid>,
}

impl TryFrom<SubscriptionRow> for Subscription {
    type Error = String;

    fn try_from(row: SubscriptionRow) -> Result<Self, Self::Error> {
        let plan_id = SubscriptionPlan::from_str(&row.plan)
            .map_err(|e| format!("Invalid plan: {}", e))?;
        let billing_cycle = match row.billing_cycle.as_str() {
            "Monthly" => BillingCycle::Monthly,
            "Yearly" => BillingCycle::Yearly,
            _ => return Err(format!("Invalid billing cycle: {}", row.billing_cycle)),
        };
        let status = match row.status.as_str() {
            "ACTIVE" => SubscriptionStatus::Active,
            "PAST_DUE" => SubscriptionStatus::PastDue,
            "CANCELED" | "CANCELLED" => SubscriptionStatus::Canceled,
            "TRIAL" => SubscriptionStatus::Trial,
            "EXPIRED" => SubscriptionStatus::Expired,
            _ => return Err(format!("Invalid status: {}", row.status)),
        };

        Ok(Self {
            id: SubscriptionId::from_uuid(row.id),
            tenant_id: TenantId::from_uuid(row.tenant_id),
            plan_id,
            billing_cycle,
            current_period_start: row.current_period_start,
            current_period_end: row.current_period_end,
            stripe_customer_id: row.stripe_customer_id,
            stripe_subscription_id: row.stripe_subscription_id,
            status,
            cancel_at_period_end: row.cancel_at_period_end,
            canceled_at: row.canceled_at,
            audit_info: AuditInfo {
                created_at: row.created_at,
                created_by: row.created_by.map(common::UserId),
                updated_at: row.updated_at,
                updated_by: row.updated_by.map(common::UserId),
            },
        })
    }
}
