#![allow(dead_code)]
#![allow(unused_imports)]

//! IAM Access Service - 访问控制服务入口
//!
//! 负责 RBAC, Policy 管理和统一鉴权

mod api;
mod application;
mod config;
mod domain;
mod error;
mod infrastructure;

use std::sync::Arc;

use bootstrap::{Infrastructure, run_server};
use tonic_reflection::server::Builder as ReflectionBuilder;
use tracing::info;

use adapter_alertmanager::{AlertmanagerClient, AlertmanagerConfig};
use adapter_clickhouse::ClickHouseBusinessEventRepository;
use adapter_etcd::{EtcdClient, EtcdConfig};
use api::proto::authorization::authorization_service_server::AuthorizationServiceServer;
use api::proto::policy::policy_service_server::PolicyServiceServer;
use api::proto::rbac::rbac_service_server::RbacServiceServer;
use api::{AuthorizationServiceImpl, PolicyServiceImpl, RbacServiceImpl};
use application::policy::PolicyCommandHandler;
use infrastructure::events::kafka_adapter::KafkaDomainEventPublisherAdapter;
use infrastructure::events::{
    BroadcastEventPublisher, ClickHouseEventHandler, DomainEventPublisher, KafkaEventPublisher,
};
use infrastructure::persistence::{
    OutboxProcessor, PostgresOutboxRepository, PostgresPermissionRepository,
    PostgresPolicyRepository, PostgresRoleRepository, PostgresUnitOfWorkFactory,
    PostgresUserRoleRepository,
};
use secrecy::{ExposeSecret, Secret};

/// 文件描述符集 (用于 gRPC 反射)
pub const FILE_DESCRIPTOR_SET: &[u8] = tonic::include_file_descriptor_set!("iam_access_descriptor");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 使用 bootstrap 统一启动模式
    let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/config");
    run_server(config_dir, |infra: Infrastructure, mut server| async move {
        info!("Initializing IAM Access Service...");

        // 获取基础设施资源
        let pool = infra.postgres_pool();
        let config = infra.config();

        // 初始化仓储
        let permission_repo = Arc::new(PostgresPermissionRepository::new(pool.clone()));
        let role_repo = Arc::new(PostgresRoleRepository::new(pool.clone()));
        let policy_repo = Arc::new(PostgresPolicyRepository::new(pool.clone()));
        // user_role_repo initialized later with cache
        let outbox_repo = Arc::new(PostgresOutboxRepository::new(pool.clone()));

        info!("Repositories initialized");

        // 初始化 Unit of Work
        let uow_factory = Arc::new(PostgresUnitOfWorkFactory::new(pool.clone()));

        // 初始化 Alertmanager Client (可选)
        let _alertmanager_client: Option<Arc<AlertmanagerClient>> = if let Some(monitoring) =
            &config.monitoring
        {
            if let Some(am_config) = &monitoring.alertmanager {
                let mut adapter_config =
                    AlertmanagerConfig::from_host_port(&am_config.host, am_config.port);
                if let (Some(username), Some(password)) = (&am_config.username, &am_config.password)
                {
                    adapter_config =
                        adapter_config.with_basic_auth(username, password.expose_secret());
                }
                match AlertmanagerClient::new(adapter_config).await {
                    Ok(client) => {
                        info!("Alertmanager client initialized");
                        Some(Arc::new(client))
                    }
                    Err(e) => {
                        tracing::error!("Failed to initialize Alertmanager client: {}", e);
                        None
                    }
                }
            } else {
                None
            }
        } else {
            None
        };

        // 初始化 Etcd (分布式锁) (可选)
        // 初始化 Etcd (分布式锁) (可选)
        let _etcd_client: Option<Arc<EtcdClient>> = if let Some(etcd_config) = &config.etcd {
            let endpoint = format!("{}:{}", etcd_config.host, etcd_config.port);
            let mut adapter_config = EtcdConfig::from_endpoint(endpoint);

            if let (Some(user), Some(password)) = (&etcd_config.username, &etcd_config.password) {
                adapter_config =
                    adapter_config.with_auth(user.clone(), password.expose_secret().clone());
            }

            match EtcdClient::new(adapter_config).await {
                Ok(client) => {
                    info!("Etcd client initialized");
                    Some(Arc::new(client))
                }
                Err(e) => {
                    tracing::error!("Failed to initialize Etcd client: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // 创建 EtcdLockService (如果 Etcd 可用)
        // 注意：目前业务层可能还没直接使用 LockService，这里先初始化备用，或直接作为 LockService 实现注入。
        // 目前 iam-access 似乎没有直接依赖 LockService 的业务，但 Plan 中提到了集成。

        // 初始化 EventPublisher (Kafka)
        let mut event_publishers: Vec<Arc<dyn DomainEventPublisher>> = Vec::new();

        use infrastructure::events::KafkaEventPublisher;

        let kafka_config = config
            .mq
            .as_ref()
            .and_then(|mq| mq.kafka.as_ref())
            .ok_or_else(|| {
                errors::AppError::internal(
                    "Kafka configuration is required but not found (mq.kafka)",
                )
            })?;
        let kafka_publisher = Arc::new(KafkaEventPublisher::new(kafka_config).map_err(|e| {
            errors::AppError::internal(format!("Failed to create Kafka publisher: {}", e))
        })?);

        // 添加 Kafka 适配器到广播列表
        event_publishers.push(Arc::new(KafkaDomainEventPublisherAdapter::new(
            kafka_publisher,
        )));

        // 初始化 ClickHouse (Audit Log) (可选)
        if let Some(clickhouse_config) = &config.clickhouse {
            // 使用 adapter_clickhouse::ClickHouseConfig
            let mut adapter_config = adapter_clickhouse::ClickHouseConfig::new(
                clickhouse_config.url.expose_secret().clone(),
                &clickhouse_config.database,
            );

            if let Some(user) = &clickhouse_config.user {
                if let Some(password) = &clickhouse_config.password {
                    adapter_config = adapter_config.with_auth(user, password.expose_secret());
                }
            }

            match adapter_clickhouse::ClickHousePool::new(adapter_config) {
                Ok(pool) => {
                    let pool = Arc::new(pool);
                    let repo = Arc::new(ClickHouseBusinessEventRepository::new(
                        pool,
                        "business_events",
                    ));

                    let ch_handler = ClickHouseEventHandler::new(repo);
                    event_publishers.push(Arc::new(ch_handler));
                    info!("ClickHouse event handler initialized");
                }
                Err(e) => {
                    tracing::error!("Failed to initialize ClickHouse pool: {}", e);
                }
            }
        }
        let broadcast_publisher = Arc::new(BroadcastEventPublisher::new(event_publishers));

        // 启动 Outbox Processor (替代 OutboxPublisher)
        // 配置可以从 config loading，这里暂时使用默认或简单配置
        use infrastructure::persistence::outbox_processor::OutboxProcessorConfig;
        let processor_config = OutboxProcessorConfig::default(); // 可以根据需要调整

        let outbox_processor = Arc::new(OutboxProcessor::new(
            outbox_repo,
            broadcast_publisher,
            processor_config,
        ));

        let _processor_handle = outbox_processor.start();
        info!("Outbox processor started");

        // 初始化增强的缓存
        use infrastructure::cache::{AuthCacheConfig, CacheStrategyConfig, create_enhanced_cache};

        // 配置缓存策略
        let cache_config = CacheStrategyConfig {
            enable_multi_layer: true,          // 启用多层缓存（L1 内存 + L2 Redis）
            enable_avalanche_protection: true, // 启用雪崩防护（TTL 抖动 + Singleflight）
            enable_bloom_filter: false,        // 布隆过滤器（可选，需要 RedisBloom）
            enable_cache_warming: true,        // 启用缓存预热
            jitter_range_secs: 30,             // TTL 抖动范围：±15 秒
            auth_cache_config: AuthCacheConfig {
                user_roles_ttl_secs: 300, // 用户角色缓存 5 分钟
                role_ttl_secs: 600,       // 角色缓存 10 分钟
                policy_ttl_secs: 600,     // 策略缓存 10 分钟
            },
            ..Default::default()
        };

        // 创建增强的缓存（带雪崩防护、多层缓存、自动降级）
        let redis_conn = infra.redis_connection_manager();
        let auth_cache = create_enhanced_cache(redis_conn, cache_config.clone());

        info!("Enhanced cache initialized with multi-layer and avalanche protection");

        // 更新 UserRoleRepository 使用缓存
        let user_role_repo =
            Arc::new(PostgresUserRoleRepository::new(pool.clone()).with_cache(auth_cache.clone()));

        // 创建 gRPC 服务
        let rbac_service = RbacServiceImpl::new(
            role_repo.clone(),
            permission_repo.clone(),
            user_role_repo.clone(),
            uow_factory.clone(),
        );

        let policy_cmd_handler = PolicyCommandHandler::new(uow_factory.clone());
        let policy_service = PolicyServiceImpl::new(policy_cmd_handler, policy_repo.clone());

        let authorization_service =
            AuthorizationServiceImpl::new(policy_repo.clone(), user_role_repo.clone());

        info!("gRPC services created");

        // 可选：启动缓存预热（后台任务）
        if cache_config.enable_cache_warming {
            use infrastructure::cache::start_cache_warming;

            tokio::spawn({
                let auth_cache = auth_cache.clone();
                let policy_repo = policy_repo.clone();
                let role_repo = role_repo.clone();

                async move {
                    info!("Starting cache warming...");

                    // 动态获取需要预热的租户列表
                    use crate::domain::role::RoleRepository;
                    match role_repo.list_active_tenants().await {
                        Ok(tenant_ids) => {
                            let tenant_ids: Vec<common::TenantId> = tenant_ids;
                            info!("Starting cache warming for {} tenants", tenant_ids.len());
                            if let Err(e) =
                                start_cache_warming(auth_cache, policy_repo, role_repo, tenant_ids)
                                    .await
                            {
                                tracing::warn!("Cache warming failed: {}", e);
                            } else {
                                info!("Cache warming completed successfully");
                            }
                        }
                        Err(e) => {
                            tracing::warn!("Failed to list active tenants for warming: {}", e);
                        }
                    }
                }
            });
        }

        // 构建反射服务
        let reflection_service = ReflectionBuilder::configure()
            .register_encoded_file_descriptor_set(FILE_DESCRIPTOR_SET)
            .build_v1()?;

        // 注册服务并启动
        // 使用 with_interceptor 注入追踪拦截器
        use api::grpc::tracing_interceptor;

        Ok(server
            .add_service(RbacServiceServer::with_interceptor(
                rbac_service,
                tracing_interceptor,
            ))
            .add_service(AuthorizationServiceServer::with_interceptor(
                authorization_service,
                tracing_interceptor,
            ))
            .add_service(PolicyServiceServer::with_interceptor(
                policy_service,
                tracing_interceptor,
            ))
            .add_service(reflection_service))
    })
    .await
}
