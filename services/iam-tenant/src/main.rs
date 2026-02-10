//! IAM 租户管理服务入口
//!
//! 使用 bootstrap 统一启动模式

#![allow(dead_code)]

mod api;
mod application;
mod config;
mod domain;
mod error;
mod infrastructure;

use std::sync::Arc;
use std::time::Duration;

use api::grpc::{TenantServiceImpl, TenantServiceServer};
use adapter_postgres::PostgresOutbox;
use bootstrap::{run_server, Infrastructure};
use domain::repositories::*;
use infrastructure::cache::{RedisTenantCache, TenantCache};
use infrastructure::events::{
    BroadcastEventPublisher, EventPublisher, EventStoreRepository, KafkaEventPublisher,
    LoggingEventPublisher, OutboxProcessor, OutboxProcessorConfig, PostgresEventStore,
    PostgresEventStoreRepository,
};
use infrastructure::persistence::*;
use ports::{CachePort, OutboxPort};
use tonic::transport::Server;
use tonic_reflection::server::Builder as ReflectionBuilder;
use tracing::{info, warn};

/// 文件描述符集 (用于 gRPC 反射)
pub const FILE_DESCRIPTOR_SET: &[u8] =
    tonic::include_file_descriptor_set!("iam_tenant_descriptor");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/config");
    run_server(config_dir, |infra: Infrastructure, mut server: Server| async move {
        // 从 Infrastructure 获取资源
        let pool = infra.postgres_pool();
        let token_service = infra.token_service();

        // 组装 Cache
        let cache: Arc<dyn CachePort> = Arc::new(infra.redis_cache());

        // 组装租户缓存
        let tenant_cache: Arc<dyn TenantCache> = Arc::new(RedisTenantCache::new(cache.clone()));

        // 组装事件存储 (持久化到 PostgreSQL)
        let event_store_publisher: Arc<dyn EventPublisher> =
            Arc::new(PostgresEventStore::new(pool.clone()));

        // 组装日志事件发布器
        let logging_publisher: Arc<dyn EventPublisher> = Arc::new(LoggingEventPublisher);

        // 组装 Kafka 事件发布器
        let kafka_config = infra.config().mq.as_ref().and_then(|mq| mq.kafka.as_ref());

        let kafka_event_publisher: Option<Arc<dyn EventPublisher>> =
            if let Some(kafka_config) = kafka_config {
                match KafkaEventPublisher::new(kafka_config, "tenant_domain_events") {
                    Ok(kafka_publisher) => {
                        info!("Kafka event publisher initialized");
                        Some(Arc::new(kafka_publisher))
                    }
                    Err(e) => {
                        warn!(
                            "Failed to create Kafka publisher, continuing without Kafka: {}",
                            e
                        );
                        None
                    }
                }
            } else {
                warn!("Kafka not configured (mq.kafka), using logging-only event publisher");
                None
            };

        // 克隆一份 Kafka publisher 用于 Outbox 处理器
        let kafka_publisher_for_outbox = kafka_event_publisher.clone();

        // 组装广播事件发布器（EventStore + Logging + Kafka）
        let mut event_publishers: Vec<Arc<dyn EventPublisher>> =
            vec![event_store_publisher, logging_publisher];

        if let Some(kafka_pub) = kafka_event_publisher {
            event_publishers.push(kafka_pub);
        }

        let event_publisher: Arc<dyn EventPublisher> =
            Arc::new(BroadcastEventPublisher::new(event_publishers));

        // 组装 Outbox 和后台处理器
        let outbox: Arc<dyn OutboxPort> = Arc::new(PostgresOutbox::new(pool.clone()));

        // Outbox 处理器使用 Kafka publisher（如果可用）或 Logging publisher 作为重试目标
        let outbox_retry_publisher: Arc<dyn EventPublisher> = kafka_publisher_for_outbox
            .unwrap_or_else(|| Arc::new(LoggingEventPublisher));

        let outbox_processor = Arc::new(OutboxProcessor::new(
            outbox,
            outbox_retry_publisher,
            OutboxProcessorConfig::default(),
        ));

        // 启动 Outbox 后台处理任务
        use tokio_util::sync::CancellationToken;
        let shutdown_token = CancellationToken::new();
        let outbox_shutdown_token = shutdown_token.clone();

        let _outbox_handle = outbox_processor.clone().start(outbox_shutdown_token);
        info!("Outbox processor started");

        // 监听 shutdown 信号并取消后台任务
        let shutdown_token_spawn = shutdown_token.clone();
        tokio::spawn(async move {
            bootstrap::shutdown_signal().await;
            tracing::info!("Shutdown signal received, cancelling background tasks...");
            shutdown_token_spawn.cancel();
        });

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
        let admin_repo: Arc<dyn TenantAdminRepository> =
            Arc::new(PostgresTenantAdminRepository::new(pool.clone()));

        // 组装 Unit of Work 工厂
        let uow_factory: Arc<dyn domain::unit_of_work::UnitOfWorkFactory> =
            Arc::new(PostgresUnitOfWorkFactory::new(pool.clone()));

        // 组装 EventStoreRepository（审计查询用）
        let event_store_repo: Arc<dyn EventStoreRepository> =
            Arc::new(PostgresEventStoreRepository::new(pool.clone()));

        // 组装 CleanupTask 并启动
        let cleanup_task = Arc::new(infrastructure::cleanup::CleanupTask::new(
            tenant_repo.clone(),
            subscription_repo.clone(),
            quota_repo.clone(),
            event_publisher.clone(),
            Duration::from_secs(3600),
        ));
        let cleanup_shutdown_token = shutdown_token.clone();
        let _cleanup_handle = cleanup_task.start(cleanup_shutdown_token);
        info!("Periodic cleanup task started");

        // 组装 LockService (Etcd)
        let lock_service: Option<Arc<dyn domain::services::lock::LockService>> =
            if let Some(etcd_config) = &infra.config().etcd {
                use secrecy::ExposeSecret;
                let endpoints = vec![format!("{}:{}", etcd_config.host, etcd_config.port)];

                let adapter_config = adapter_etcd::EtcdConfig {
                    endpoints,
                    username: etcd_config.username.clone(),
                    password: etcd_config
                        .password
                        .as_ref()
                        .map(|p| p.expose_secret().clone()),
                    connect_timeout_secs: 5,
                };

                match adapter_etcd::EtcdClient::new(adapter_config).await {
                    Ok(client) => {
                        let client = Arc::new(tokio::sync::Mutex::new(client));
                        info!("Etcd lock service initialized");
                        Some(Arc::new(
                            infrastructure::lock::EtcdLockService::new(client),
                        ))
                    }
                    Err(e) => {
                        warn!("Failed to create Etcd client, continuing without lock service: {}", e);
                        None
                    }
                }
            } else {
                warn!("Etcd not configured, lock service unavailable");
                None
            };

        // 组装 Service
        let service = TenantServiceImpl::new(
            tenant_repo,
            subscription_repo,
            quota_repo,
            feature_flag_repo,
            config_repo,
            admin_repo,
            token_service,
            tenant_cache,
            event_publisher,
            lock_service,
            event_store_repo,
            uow_factory,
        );

        // 构建 gRPC 反射服务
        let reflection_service = ReflectionBuilder::configure()
            .register_encoded_file_descriptor_set(FILE_DESCRIPTOR_SET)
            .build_v1()?;

        let router = server
            .add_service(TenantServiceServer::new(service))
            .add_service(reflection_service);

        Ok(router) as Result<tonic::transport::server::Router, Box<dyn std::error::Error>>
    })
    .await?;

    info!("IAM Tenant Service stopped");
    Ok(())
}
