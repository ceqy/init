//! PostgreSQL Unit of Work 实现

use async_trait::async_trait;
use errors::{AppError, AppResult};
use sqlx::{PgPool, Postgres, Transaction};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::domain::repositories::*;
use crate::domain::unit_of_work::{UnitOfWork, UnitOfWorkFactory};
use super::tx_repositories::*;

// =============================================================================
// Factory
// =============================================================================

pub struct PostgresUnitOfWorkFactory {
    pool: PgPool,
}

impl PostgresUnitOfWorkFactory {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UnitOfWorkFactory for PostgresUnitOfWorkFactory {
    async fn begin(&self) -> AppResult<Box<dyn UnitOfWork>> {
        let tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::database(format!("Failed to begin transaction: {}", e)))?;

        Ok(Box::new(PostgresUnitOfWork::new(tx)))
    }
}

// =============================================================================
// Unit of Work
// =============================================================================

#[allow(dead_code)]
pub struct PostgresUnitOfWork {
    tx: SharedTx,
    tenant_repo: TxTenantRepository,
    subscription_repo: TxSubscriptionRepository,
    quota_repo: TxTenantQuotaRepository,
    feature_flag_repo: TxFeatureFlagRepository,
    config_repo: TxTenantConfigRepository,
    tenant_admin_repo: TxTenantAdminRepository,
}

impl PostgresUnitOfWork {
    fn new(tx: Transaction<'static, Postgres>) -> Self {
        let tx = Arc::new(Mutex::new(Some(tx)));

        Self {
            tx: tx.clone(),
            tenant_repo: TxTenantRepository::new(tx.clone()),
            subscription_repo: TxSubscriptionRepository::new(tx.clone()),
            quota_repo: TxTenantQuotaRepository::new(tx.clone()),
            feature_flag_repo: TxFeatureFlagRepository::new(tx.clone()),
            config_repo: TxTenantConfigRepository::new(tx.clone()),
            tenant_admin_repo: TxTenantAdminRepository::new(tx.clone()),
        }
    }
}

#[async_trait]
impl UnitOfWork for PostgresUnitOfWork {
    fn tenants(&self) -> &dyn TenantRepository {
        &self.tenant_repo
    }

    fn subscriptions(&self) -> &dyn SubscriptionRepository {
        &self.subscription_repo
    }

    fn quotas(&self) -> &dyn TenantQuotaRepository {
        &self.quota_repo
    }

    fn feature_flags(&self) -> &dyn FeatureFlagRepository {
        &self.feature_flag_repo
    }

    fn configs(&self) -> &dyn TenantConfigRepository {
        &self.config_repo
    }

    fn tenant_admins(&self) -> &dyn TenantAdminRepository {
        &self.tenant_admin_repo
    }

    async fn commit(self: Box<Self>) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard
            .take()
            .ok_or_else(|| AppError::internal("Transaction already consumed"))?;

        tx.commit()
            .await
            .map_err(|e| AppError::database(format!("Failed to commit transaction: {}", e)))?;

        Ok(())
    }

    async fn rollback(self: Box<Self>) -> AppResult<()> {
        let mut guard = self.tx.lock().await;
        let tx = guard
            .take()
            .ok_or_else(|| AppError::internal("Transaction already consumed"))?;

        tx.rollback()
            .await
            .map_err(|e| AppError::database(format!("Failed to rollback transaction: {}", e)))?;

        Ok(())
    }
}
