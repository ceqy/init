//! 定期清理后台任务
//!
//! 定期处理：
//! - 过期订阅状态更新
//! - 试用到期租户挂起
//! - 配额重置

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use tokio::time::interval;
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};

use crate::domain::entities::{SubscriptionStatus, TenantStatus};
use crate::domain::repositories::{SubscriptionRepository, TenantQuotaRepository, TenantRepository};
use crate::infrastructure::events::{EventPublisher, TenantDomainEvent};

pub struct CleanupTask {
    tenant_repo: Arc<dyn TenantRepository>,
    subscription_repo: Arc<dyn SubscriptionRepository>,
    quota_repo: Arc<dyn TenantQuotaRepository>,
    event_publisher: Arc<dyn EventPublisher>,
    interval: Duration,
}

impl CleanupTask {
    pub fn new(
        tenant_repo: Arc<dyn TenantRepository>,
        subscription_repo: Arc<dyn SubscriptionRepository>,
        quota_repo: Arc<dyn TenantQuotaRepository>,
        event_publisher: Arc<dyn EventPublisher>,
        interval: Duration,
    ) -> Self {
        Self {
            tenant_repo,
            subscription_repo,
            quota_repo,
            event_publisher,
            interval,
        }
    }

    pub fn start(self: Arc<Self>, shutdown: CancellationToken) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            info!("Cleanup task started");
            let mut ticker = interval(self.interval);

            loop {
                tokio::select! {
                    _ = ticker.tick() => {
                        if let Err(e) = self.run_cleanup().await {
                            error!(error = %e, "Failed to run periodic cleanup");
                        }
                    }
                    _ = shutdown.cancelled() => {
                        info!("Cleanup task received shutdown signal");
                        break;
                    }
                }
            }
            info!("Cleanup task stopped");
        })
    }

    async fn run_cleanup(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.expire_subscriptions().await?;
        self.expire_trials().await?;
        self.reset_quotas().await?;
        Ok(())
    }

    /// 将已过期的 ACTIVE 订阅标记为 Expired
    async fn expire_subscriptions(&self) -> Result<(), Box<dyn std::error::Error>> {
        let expired = self.subscription_repo.find_expired().await?;
        if expired.is_empty() {
            return Ok(());
        }

        info!(count = expired.len(), "Processing expired subscriptions");

        for mut sub in expired {
            sub.status = SubscriptionStatus::Expired;
            sub.audit_info.updated_at = Utc::now();

            if let Err(e) = self.subscription_repo.update(&sub).await {
                warn!(
                    subscription_id = %sub.id,
                    error = %e,
                    "Failed to expire subscription"
                );
                continue;
            }

            self.event_publisher
                .publish(TenantDomainEvent::Subscription(
                    crate::domain::events::SubscriptionEvent::Canceled {
                        id: sub.id.to_string(),
                        tenant_id: sub.tenant_id.to_string(),
                        immediate: true,
                    },
                ))
                .await;
        }

        Ok(())
    }

    /// 将试用到期的租户标记为 Suspended
    async fn expire_trials(&self) -> Result<(), Box<dyn std::error::Error>> {
        let trials = self
            .tenant_repo
            .find_by_status(TenantStatus::Trial, 1000, 0)
            .await?;

        let now = Utc::now();
        let mut expired_count = 0u32;

        for mut tenant in trials {
            let is_expired = tenant
                .trial_end_date
                .map(|end| end < now)
                .unwrap_or(false);

            if !is_expired {
                continue;
            }

            tenant.status = TenantStatus::Suspended;
            tenant.audit_info.updated_at = now;

            if let Err(e) = self.tenant_repo.update(&tenant).await {
                warn!(
                    tenant_id = %tenant.id,
                    error = %e,
                    "Failed to suspend expired trial tenant"
                );
                continue;
            }

            expired_count += 1;

            self.event_publisher
                .publish(TenantDomainEvent::Tenant(
                    crate::domain::events::TenantEvent::Suspended {
                        id: tenant.id.to_string(),
                        slug: tenant.slug.to_string(),
                        reason: "Trial period expired".to_string(),
                        old_status: "Trial".to_string(),
                    },
                ))
                .await;
        }

        if expired_count > 0 {
            info!(count = expired_count, "Suspended expired trial tenants");
        }

        Ok(())
    }

    /// 重置需要重置的配额
    async fn reset_quotas(&self) -> Result<(), Box<dyn std::error::Error>> {
        // 获取所有租户，逐个检查配额
        let tenants = self.tenant_repo.list(1000, 0).await?;
        let mut reset_count = 0u32;

        for tenant in &tenants {
            let quotas = self.quota_repo.find_by_tenant_id(&tenant.id).await?;

            for mut quota in quotas {
                if !quota.should_reset() {
                    continue;
                }

                if let Ok(event) = quota.reset() {
                    if let Err(e) = self.quota_repo.update(&quota).await {
                        warn!(
                            tenant_id = %tenant.id,
                            quota_key = %quota.quota_key,
                            error = %e,
                            "Failed to reset quota"
                        );
                        continue;
                    }

                    reset_count += 1;
                    self.event_publisher
                        .publish(TenantDomainEvent::Quota(event))
                        .await;
                }
            }
        }

        if reset_count > 0 {
            info!(count = reset_count, "Reset expired quotas");
        }

        Ok(())
    }
}
