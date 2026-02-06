//! IAM 租户管理服务入口
//!
//! 使用 bootstrap 统一启动模式

mod api;
mod application;
mod config;
mod domain;
mod error;
mod infrastructure;

use std::sync::Arc;

use api::grpc::{TenantServiceImpl, TenantServiceServer};
use bootstrap::{run, Infrastructure};
use domain::repositories::*;
use infrastructure::cache::{RedisTenantCache, TenantCache};
use infrastructure::events::{
    BroadcastEventPublisher, EventPublisher, KafkaEventPublisher, LoggingEventPublisher,
};
use infrastructure::persistence::*;
use ports::CachePort;
use tracing::{info, warn};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    run("config", |infra: Infrastructure| async move {
        // 从 Infrastructure 获取资源
        let pool = infra.postgres_pool();
        let token_service = infra.token_service();

        // 组装 Cache
        let cache: Arc<dyn CachePort> = Arc::new(infra.redis_cache());

        // 组装租户缓存
        let tenant_cache: Arc<dyn TenantCache> = Arc::new(RedisTenantCache::new(cache.clone()));

        // 组装事件发布器
        let event_publisher: Arc<dyn EventPublisher> = {
            let logging_publisher: Arc<dyn EventPublisher> = Arc::new(LoggingEventPublisher);

            let kafka_config = infra.config().mq.as_ref().and_then(|mq| mq.kafka.as_ref());

            if let Some(kafka_config) = kafka_config {
                match KafkaEventPublisher::new(kafka_config, "tenant_domain_events") {
                    Ok(kafka_publisher) => {
                        info!("Kafka event publisher initialized");
                        let kafka_publisher: Arc<dyn EventPublisher> = Arc::new(kafka_publisher);
                        Arc::new(BroadcastEventPublisher::new(vec![
                            logging_publisher,
                            kafka_publisher,
                        ]))
                    }
                    Err(e) => {
                        warn!("Failed to create Kafka publisher, falling back to logging only: {}", e);
                        logging_publisher
                    }
                }
            } else {
                warn!("Kafka not configured (mq.kafka), using logging-only event publisher");
                logging_publisher
            }
        };

        // 组装所有 Repositories
        let tenant_repo: Arc<dyn TenantRepository> =
            Arc::new(PostgresTenantRepository::new(pool.clone()));
        let subscription_repo: Arc<dyn SubscriptionRepository> =
            Arc::new(PostgresSubscriptionRepository::new(pool.clone()));
        let quota_repo: Arc<dyn TenantQuotaRepository> =
            Arc::new(PostgresTenantQuotaRepository::new(pool.clone()));
        let feature_flag_repo: Arc<dyn FeatureFlagRepository> =
            Arc::new(PostgresFeatureFlagRepository::new(pool.clone()));
        let config_repo: Arc<dyn TenantConfigRepository> =
            Arc::new(PostgresTenantConfigRepository::new(pool.clone()));

        // 组装 Service
        let service = TenantServiceImpl::new(
            tenant_repo,
            subscription_repo,
            quota_repo,
            feature_flag_repo,
            config_repo,
            token_service,
            tenant_cache,
            event_publisher,
        );

        TenantServiceServer::new(service)
    })
    .await
}
