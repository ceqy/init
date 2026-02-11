//! 事务感知的 Repository 实现
//!
//! 这些 Repository 使用共享的 Transaction 而非 PgPool。

use async_trait::async_trait;
use common::UserId;
use errors::{AppError, AppResult};
use sqlx::{Postgres, Transaction};
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use common::AuditInfo;
use std::str::FromStr;

use crate::domain::entities::*;
use crate::domain::repositories::*;

use crate::domain::value_objects::{Email, Slug, TenantDomain};

/// 共享事务类型
pub type SharedTx = Arc<Mutex<Option<Transaction<'static, Postgres>>>>;

/// 宏：定义 TxRepository 结构体
macro_rules! define_tx_repo {
    ($name:ident) => {
        pub struct $name {
            tx: SharedTx,
        }
        impl $name {
            pub fn new(tx: SharedTx) -> Self {
                Self { tx }
            }
        }
    };
}

define_tx_repo!(TxTenantRepository);
define_tx_repo!(TxSubscriptionRepository);
define_tx_repo!(TxTenantQuotaRepository);
define_tx_repo!(TxFeatureFlagRepository);
define_tx_repo!(TxTenantConfigRepository);
define_tx_repo!(TxTenantAdminRepository);

// =============================================================================
// TxTenantRepository
// =============================================================================

#[async_trait]
impl TenantRepository for TxTenantRepository {
    async fn find_by_id(&self, id: &TenantId) -> AppResult<Option<Tenant>> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;

        let row = sqlx::query_as::<_, TenantRow>(
            r#"SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants WHERE id = $1"#,
        )
        .bind(id.0)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| AppError::database(format!("Failed to find Tenant: {}", e)))?;

        Ok(row.and_then(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow");
                None
            }
        }))
    }

    async fn find_by_slug(&self, slug: &str) -> AppResult<Option<Tenant>> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;

        let row = sqlx::query_as::<_, TenantRow>(
            r#"SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants WHERE slug = $1"#,
        )
        .bind(slug)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| AppError::database(format!("Failed to find Tenant by slug: {}", e)))?;

        Ok(row.and_then(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow");
                None
            }
        }))
    }

    async fn find_by_domain(&self, _domain: &str) -> AppResult<Option<Tenant>> {
        unimplemented!("Use pool-based repository for reads")
    }

    async fn save(&self, tenant: &Tenant) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;

        let password_policy_json = serde_json::to_value(&tenant.password_policy)
            .map_err(|e| AppError::internal(format!("Failed to serialize password policy: {}", e)))?;
        let session_policy_json = serde_json::to_value(&tenant.session_policy)
            .map_err(|e| AppError::internal(format!("Failed to serialize session policy: {}", e)))?;

        sqlx::query(
            r#"INSERT INTO tenants (
                id, slug, domain, name, description, email, phone,
                parent_tenant_id, hierarchy_level, region_id, isolation_level,
                status, trial_start_date, trial_end_date, encryption_key_id,
                ip_whitelist, password_policy, session_policy, metadata,
                created_at, created_by, updated_at, updated_by
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23)"#,
        )
        .bind(tenant.id.0).bind(tenant.slug.as_ref()).bind(tenant.domain.as_ref().map(|d| d.as_ref()))
        .bind(&tenant.name).bind(&tenant.description).bind(tenant.email.as_ref()).bind(&tenant.phone)
        .bind(tenant.parent_tenant_id.as_ref().map(|id| id.0))
        .bind(tenant.hierarchy_level as i32).bind(tenant.region_id)
        .bind(tenant.isolation_level.to_string()).bind(tenant.status.to_string())
        .bind(tenant.trial_start_date).bind(tenant.trial_end_date)
        .bind(&tenant.encryption_key_id).bind(&tenant.ip_whitelist)
        .bind(password_policy_json).bind(session_policy_json).bind(&tenant.metadata)
        .bind(tenant.audit_info.created_at).bind(tenant.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(tenant.audit_info.updated_at).bind(tenant.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to save Tenant: {}", e)))?;
        Ok(())
    }

    async fn update(&self, tenant: &Tenant) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;

        let password_policy_json = serde_json::to_value(&tenant.password_policy)
            .map_err(|e| AppError::internal(format!("Failed to serialize password policy: {}", e)))?;
        let session_policy_json = serde_json::to_value(&tenant.session_policy)
            .map_err(|e| AppError::internal(format!("Failed to serialize session policy: {}", e)))?;

        sqlx::query(
            r#"UPDATE tenants SET slug=$2, domain=$3, name=$4, description=$5, email=$6, phone=$7,
                parent_tenant_id=$8, hierarchy_level=$9, region_id=$10, isolation_level=$11,
                status=$12, trial_start_date=$13, trial_end_date=$14, encryption_key_id=$15,
                ip_whitelist=$16, password_policy=$17, session_policy=$18, metadata=$19,
                updated_at=$20, updated_by=$21
            WHERE id=$1"#,
        )
        .bind(tenant.id.0).bind(tenant.slug.as_ref()).bind(tenant.domain.as_ref().map(|d| d.as_ref()))
        .bind(&tenant.name).bind(&tenant.description).bind(tenant.email.as_ref()).bind(&tenant.phone)
        .bind(tenant.parent_tenant_id.as_ref().map(|id| id.0))
        .bind(tenant.hierarchy_level as i32).bind(tenant.region_id)
        .bind(tenant.isolation_level.to_string()).bind(tenant.status.to_string())
        .bind(tenant.trial_start_date).bind(tenant.trial_end_date)
        .bind(&tenant.encryption_key_id).bind(&tenant.ip_whitelist)
        .bind(password_policy_json).bind(session_policy_json).bind(&tenant.metadata)
        .bind(tenant.audit_info.updated_at).bind(tenant.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to update Tenant: {}", e)))?;
        Ok(())
    }

    async fn delete(&self, id: &TenantId) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query("DELETE FROM tenants WHERE id = $1").bind(id.0)
            .execute(&mut **tx).await
            .map_err(|e| AppError::database(format!("Failed to delete Tenant: {}", e)))?;
        Ok(())
    }

    async fn exists(&self, id: &TenantId) -> AppResult<bool> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;

        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE id = $1)")
                .bind(id.0)
                .fetch_one(&mut **tx)
                .await
                .map_err(|e| AppError::database(format!("Failed to check existence: {}", e)))?;

        Ok(result.0)
    }

    async fn slug_exists(&self, slug: &str) -> AppResult<bool> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;

        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE slug = $1)")
                .bind(slug)
                .fetch_one(&mut **tx)
                .await
                .map_err(|e| AppError::database(format!("Failed to check slug existence: {}", e)))?;

        Ok(result.0)
    }
    async fn domain_exists(&self, _domain: &str) -> AppResult<bool> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_status(&self, _s: TenantStatus, _l: i64, _o: i64) -> AppResult<Vec<Tenant>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_region(&self, _r: Uuid, _l: i64, _o: i64) -> AppResult<Vec<Tenant>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_children(&self, _id: &TenantId) -> AppResult<Vec<Tenant>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn list(&self, _l: i64, _o: i64) -> AppResult<Vec<Tenant>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn count(&self) -> AppResult<i64> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn count_by_status(&self, _s: TenantStatus) -> AppResult<i64> {
        unimplemented!("Use pool-based repository for reads")
    }
}

// =============================================================================
// TxSubscriptionRepository
// =============================================================================

#[async_trait]
impl SubscriptionRepository for TxSubscriptionRepository {
    async fn find_by_id(&self, _id: &SubscriptionId) -> AppResult<Option<Subscription>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Option<Subscription>> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;

        let row = sqlx::query_as::<_, SubscriptionRow>(
            r#"SELECT id, tenant_id, plan_id as plan, billing_cycle,
                   current_period_start, current_period_end,
                   stripe_customer_id, stripe_subscription_id,
                   status, cancel_at_period_end, canceled_at,
                   created_at, created_by, updated_at, updated_by
            FROM subscriptions
            WHERE tenant_id = $1 AND status IN ('ACTIVE', 'TRIAL')
            ORDER BY created_at DESC
            LIMIT 1"#,
        )
        .bind(tenant_id.0)
        .fetch_optional(&mut **tx)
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

    async fn save(&self, sub: &Subscription) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"INSERT INTO subscriptions (
                id, tenant_id, plan_id, billing_cycle,
                current_period_start, current_period_end,
                stripe_customer_id, stripe_subscription_id,
                status, cancel_at_period_end, canceled_at,
                created_at, created_by, updated_at, updated_by
            ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)"#,
        )
        .bind(sub.id.0).bind(sub.tenant_id.0)
        .bind(sub.plan_id.to_string()).bind(sub.billing_cycle.to_string())
        .bind(sub.current_period_start).bind(sub.current_period_end)
        .bind(&sub.stripe_customer_id).bind(&sub.stripe_subscription_id)
        .bind(sub.status.to_string()).bind(sub.cancel_at_period_end).bind(sub.canceled_at)
        .bind(sub.audit_info.created_at).bind(sub.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(sub.audit_info.updated_at).bind(sub.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to save Subscription: {}", e)))?;
        Ok(())
    }

    async fn update(&self, sub: &Subscription) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"UPDATE subscriptions SET plan_id=$2, billing_cycle=$3,
                current_period_start=$4, current_period_end=$5,
                stripe_customer_id=$6, stripe_subscription_id=$7,
                status=$8, cancel_at_period_end=$9, canceled_at=$10,
                updated_at=$11, updated_by=$12
            WHERE id=$1"#,
        )
        .bind(sub.id.0)
        .bind(sub.plan_id.to_string()).bind(sub.billing_cycle.to_string())
        .bind(sub.current_period_start).bind(sub.current_period_end)
        .bind(&sub.stripe_customer_id).bind(&sub.stripe_subscription_id)
        .bind(sub.status.to_string()).bind(sub.cancel_at_period_end).bind(sub.canceled_at)
        .bind(sub.audit_info.updated_at).bind(sub.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to update Subscription: {}", e)))?;
        Ok(())
    }

    async fn delete(&self, id: &SubscriptionId) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query("DELETE FROM subscriptions WHERE id = $1").bind(id.0)
            .execute(&mut **tx).await
            .map_err(|e| AppError::database(format!("Failed to delete Subscription: {}", e)))?;
        Ok(())
    }

    async fn exists(&self, _id: &SubscriptionId) -> AppResult<bool> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_expiring_soon(&self, _days: i32) -> AppResult<Vec<Subscription>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_expired(&self) -> AppResult<Vec<Subscription>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn list(&self, _t: Option<TenantId>, _p: Option<String>, _pg: i32, _ps: i32) -> AppResult<(Vec<Subscription>, i64)> {
        unimplemented!("Use pool-based repository for reads")
    }
}

// =============================================================================
// TxTenantQuotaRepository
// =============================================================================

#[async_trait]
impl TenantQuotaRepository for TxTenantQuotaRepository {
    async fn find_by_id(&self, _id: &TenantQuotaId) -> AppResult<Option<TenantQuota>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_id(&self, _id: &TenantId) -> AppResult<Vec<TenantQuota>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_and_resource(&self, _t: &TenantId, _r: &str) -> AppResult<Option<TenantQuota>> {
        unimplemented!("Use pool-based repository for reads")
    }

    async fn save(&self, quota: &TenantQuota) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"INSERT INTO tenant_quotas (id, tenant_id, quota_key, limit_value, current_usage,
                created_at, created_by, updated_at, updated_by)
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)"#,
        )
        .bind(quota.id.0).bind(quota.tenant_id.0)
        .bind(&quota.quota_key).bind(quota.limit_value).bind(quota.current_usage)
        .bind(quota.audit_info.created_at).bind(quota.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(quota.audit_info.updated_at).bind(quota.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to save TenantQuota: {}", e)))?;
        Ok(())
    }

    async fn update(&self, quota: &TenantQuota) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"UPDATE tenant_quotas SET tenant_id=$2, quota_key=$3, limit_value=$4,
                current_usage=$5, updated_at=$6, updated_by=$7
            WHERE id=$1"#,
        )
        .bind(quota.id.0).bind(quota.tenant_id.0)
        .bind(&quota.quota_key).bind(quota.limit_value).bind(quota.current_usage)
        .bind(quota.audit_info.updated_at).bind(quota.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to update TenantQuota: {}", e)))?;
        Ok(())
    }

    async fn delete(&self, id: &TenantQuotaId) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query("DELETE FROM tenant_quotas WHERE id = $1").bind(id.0)
            .execute(&mut **tx).await
            .map_err(|e| AppError::database(format!("Failed to delete TenantQuota: {}", e)))?;
        Ok(())
    }

    async fn exists(&self, _id: &TenantQuotaId) -> AppResult<bool> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn save_batch(&self, _quotas: &[TenantQuota]) -> AppResult<()> {
        unimplemented!("Use pool-based repository for batch ops")
    }
    async fn atomic_increment(&self, _t: &TenantId, _k: &str, _a: i64) -> AppResult<TenantQuota> {
        unimplemented!("Use pool-based repository for atomic ops")
    }
    async fn find_exceeded(&self, _t: &TenantId) -> AppResult<Vec<TenantQuota>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn list(&self, _t: Option<TenantId>, _r: Option<String>, _pg: i32, _ps: i32) -> AppResult<(Vec<TenantQuota>, i64)> {
        unimplemented!("Use pool-based repository for reads")
    }
}

// =============================================================================
// TxFeatureFlagRepository
// =============================================================================

#[async_trait]
impl FeatureFlagRepository for TxFeatureFlagRepository {
    async fn find_by_id(&self, _id: &FeatureFlagId) -> AppResult<Option<FeatureFlag>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_id(&self, _id: &TenantId) -> AppResult<Vec<FeatureFlag>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_and_key(&self, _t: &TenantId, _k: &str) -> AppResult<Option<FeatureFlag>> {
        unimplemented!("Use pool-based repository for reads")
    }

    async fn save(&self, ff: &FeatureFlag) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"INSERT INTO tenant_feature_flags (id, tenant_id, feature_key, enabled, config,
                created_at, created_by, updated_at, updated_by)
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)"#,
        )
        .bind(ff.id.0).bind(ff.tenant_id.0)
        .bind(&ff.feature_key).bind(ff.enabled).bind(&ff.config)
        .bind(ff.audit_info.created_at).bind(ff.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(ff.audit_info.updated_at).bind(ff.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to save FeatureFlag: {}", e)))?;
        Ok(())
    }

    async fn update(&self, ff: &FeatureFlag) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"UPDATE tenant_feature_flags SET tenant_id=$2, feature_key=$3, enabled=$4, config=$5,
                updated_at=$6, updated_by=$7
            WHERE id=$1"#,
        )
        .bind(ff.id.0).bind(ff.tenant_id.0)
        .bind(&ff.feature_key).bind(ff.enabled).bind(&ff.config)
        .bind(ff.audit_info.updated_at).bind(ff.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to update FeatureFlag: {}", e)))?;
        Ok(())
    }

    async fn delete(&self, id: &FeatureFlagId) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query("DELETE FROM tenant_feature_flags WHERE id = $1").bind(id.0)
            .execute(&mut **tx).await
            .map_err(|e| AppError::database(format!("Failed to delete FeatureFlag: {}", e)))?;
        Ok(())
    }

    async fn exists(&self, _id: &FeatureFlagId) -> AppResult<bool> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn save_batch(&self, _ffs: &[FeatureFlag]) -> AppResult<()> {
        unimplemented!("Use pool-based repository for batch ops")
    }
    async fn find_enabled(&self, _t: &TenantId) -> AppResult<Vec<FeatureFlag>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn list(&self, _t: Option<TenantId>, _e: Option<bool>, _pg: i32, _ps: i32) -> AppResult<(Vec<FeatureFlag>, i64)> {
        unimplemented!("Use pool-based repository for reads")
    }
}

// =============================================================================
// TxTenantConfigRepository
// =============================================================================

#[async_trait]
impl TenantConfigRepository for TxTenantConfigRepository {
    async fn find_by_id(&self, _id: &TenantConfigId) -> AppResult<Option<TenantConfig>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_id(&self, _id: &TenantId) -> AppResult<Vec<TenantConfig>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_and_key(&self, _t: &TenantId, _k: &str) -> AppResult<Option<TenantConfig>> {
        unimplemented!("Use pool-based repository for reads")
    }

    async fn save(&self, cfg: &TenantConfig) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"INSERT INTO tenant_configs (id, tenant_id, config_type, config_value,
                created_at, created_by, updated_at, updated_by)
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8)"#,
        )
        .bind(cfg.id.0).bind(cfg.tenant_id.0)
        .bind(&cfg.config_type).bind(&cfg.config_data)
        .bind(cfg.audit_info.created_at).bind(cfg.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(cfg.audit_info.updated_at).bind(cfg.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to save TenantConfig: {}", e)))?;
        Ok(())
    }

    async fn update(&self, cfg: &TenantConfig) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"UPDATE tenant_configs SET tenant_id=$2, config_type=$3, config_value=$4,
                updated_at=$5, updated_by=$6
            WHERE id=$1"#,
        )
        .bind(cfg.id.0).bind(cfg.tenant_id.0)
        .bind(&cfg.config_type).bind(&cfg.config_data)
        .bind(cfg.audit_info.updated_at).bind(cfg.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to update TenantConfig: {}", e)))?;
        Ok(())
    }

    async fn delete(&self, id: &TenantConfigId) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query("DELETE FROM tenant_configs WHERE id = $1").bind(id.0)
            .execute(&mut **tx).await
            .map_err(|e| AppError::database(format!("Failed to delete TenantConfig: {}", e)))?;
        Ok(())
    }

    async fn exists(&self, _id: &TenantConfigId) -> AppResult<bool> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn save_batch(&self, _cfgs: &[TenantConfig]) -> AppResult<()> {
        unimplemented!("Use pool-based repository for batch ops")
    }
    async fn list(&self, _t: Option<TenantId>, _k: Option<String>, _pg: i32, _ps: i32) -> AppResult<(Vec<TenantConfig>, i64)> {
        unimplemented!("Use pool-based repository for reads")
    }
}

// =============================================================================
// TxTenantAdminRepository
// =============================================================================

#[async_trait]
impl TenantAdminRepository for TxTenantAdminRepository {
    async fn find_by_id(&self, _id: &TenantAdminId) -> AppResult<Option<TenantAdmin>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_id(&self, _id: &TenantId) -> AppResult<Vec<TenantAdmin>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_user_id(&self, _id: &UserId) -> AppResult<Vec<TenantAdmin>> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn find_by_tenant_and_user(&self, _t: &TenantId, _u: &UserId) -> AppResult<Option<TenantAdmin>> {
        unimplemented!("Use pool-based repository for reads")
    }

    async fn save(&self, admin: &TenantAdmin) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"INSERT INTO tenant_admins (id, tenant_id, user_id, role,
                created_at, created_by, updated_at, updated_by)
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8)"#,
        )
        .bind(admin.id.0).bind(admin.tenant_id.0).bind(admin.user_id)
        .bind(&admin.role)
        .bind(admin.audit_info.created_at).bind(admin.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(admin.audit_info.updated_at).bind(admin.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to save TenantAdmin: {}", e)))?;
        Ok(())
    }

    async fn update(&self, admin: &TenantAdmin) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query(
            r#"UPDATE tenant_admins SET tenant_id=$2, user_id=$3, role=$4,
                updated_at=$5, updated_by=$6
            WHERE id=$1"#,
        )
        .bind(admin.id.0).bind(admin.tenant_id.0).bind(admin.user_id)
        .bind(&admin.role)
        .bind(admin.audit_info.updated_at).bind(admin.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&mut **tx).await
        .map_err(|e| AppError::database(format!("Failed to update TenantAdmin: {}", e)))?;
        Ok(())
    }

    async fn delete(&self, id: &TenantAdminId) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or_else(|| AppError::internal("Transaction consumed"))?;
        sqlx::query("DELETE FROM tenant_admins WHERE id = $1").bind(id.0)
            .execute(&mut **tx).await
            .map_err(|e| AppError::database(format!("Failed to delete TenantAdmin: {}", e)))?;
        Ok(())
    }

    async fn exists(&self, _id: &TenantAdminId) -> AppResult<bool> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn is_admin(&self, _t: &TenantId, _u: &UserId) -> AppResult<bool> {
        unimplemented!("Use pool-based repository for reads")
    }
    async fn list(&self, _t: Option<TenantId>, _u: Option<UserId>, _pg: i32, _ps: i32) -> AppResult<(Vec<TenantAdmin>, i64)> {
        unimplemented!("Use pool-based repository for reads")
    }
}

// =============================================================================
// Row types for query_as mapping
// =============================================================================

#[derive(sqlx::FromRow)]
struct TenantRow {
    id: Uuid,
    slug: String,
    domain: Option<String>,
    name: String,
    description: Option<String>,
    email: String,
    phone: Option<String>,
    parent_tenant_id: Option<Uuid>,
    hierarchy_level: i32,
    region_id: Uuid,
    isolation_level: String,
    status: String,
    trial_start_date: Option<chrono::DateTime<chrono::Utc>>,
    trial_end_date: Option<chrono::DateTime<chrono::Utc>>,
    encryption_key_id: Option<String>,
    ip_whitelist: Vec<String>,
    password_policy: serde_json::Value,
    session_policy: serde_json::Value,
    metadata: serde_json::Value,
    created_at: chrono::DateTime<chrono::Utc>,
    created_by: Option<Uuid>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<Uuid>,
}

impl TryFrom<TenantRow> for Tenant {
    type Error = String;

    fn try_from(row: TenantRow) -> Result<Self, Self::Error> {
        let status = TenantStatus::from_str(&row.status)
            .map_err(|e| format!("Invalid status: {}", e))?;
        let isolation_level = IsolationLevel::from_str(&row.isolation_level)
            .map_err(|e| format!("Invalid isolation level: {}", e))?;
        let password_policy: PasswordPolicy = serde_json::from_value(row.password_policy)
            .map_err(|e| format!("Invalid password policy: {}", e))?;
        let session_policy: SessionPolicy = serde_json::from_value(row.session_policy)
            .map_err(|e| format!("Invalid session policy: {}", e))?;

        Ok(Self {
            id: TenantId::from_uuid(row.id),
            slug: Slug::new_unchecked(row.slug),
            domain: row.domain.map(TenantDomain::new_unchecked),
            name: row.name,
            description: row.description,
            email: Email::new_unchecked(row.email),
            phone: row.phone,
            parent_tenant_id: row.parent_tenant_id.map(TenantId::from_uuid),
            hierarchy_level: row.hierarchy_level as u8,
            region_id: row.region_id,
            isolation_level,
            status,
            trial_start_date: row.trial_start_date,
            trial_end_date: row.trial_end_date,
            encryption_key_id: row.encryption_key_id,
            ip_whitelist: row.ip_whitelist,
            password_policy,
            session_policy,
            metadata: row.metadata,
            audit_info: AuditInfo {
                created_at: row.created_at,
                created_by: row.created_by.map(common::UserId),
                updated_at: row.updated_at,
                updated_by: row.updated_by.map(common::UserId),
            },
        })
    }
}

#[derive(sqlx::FromRow)]
struct SubscriptionRow {
    id: Uuid,
    tenant_id: Uuid,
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
    created_by: Option<Uuid>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<Uuid>,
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
