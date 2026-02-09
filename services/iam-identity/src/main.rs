#![allow(dead_code)]
#![allow(unused_imports)]

//! IAM Identity Service - 身份服务入口
//!
//! 使用 bootstrap 统一启动模式

mod api;
mod application;
mod config;
mod domain;
mod error;
mod infrastructure;

use std::sync::Arc;
use std::time::Duration;
use tracing::{info, error};
use crate::infrastructure::events::{ClickHouseEventHandler, ElasticsearchEventHandler};

use api::grpc::{
    audit_proto::audit_service_server::AuditServiceServer, audit_service::AuditServiceImpl,
    auth_proto::auth_service_server::AuthServiceServer, auth_service::AuthServiceImpl,
    oauth_proto::o_auth_service_server::OAuthServiceServer, oauth_service::OAuthServiceImpl,
    user_proto::user_service_server::UserServiceServer, user_service::UserServiceImpl,
};
// Auth handlers are used indirectly via the service - keeping module export
use adapter_email::{EmailClient, EmailSender};
use adapter_postgres::PostgresOutbox;
use application::handlers::oauth::{AuthorizeHandler, CreateClientHandler, TokenHandler};
use application::handlers::user::{
    SendEmailVerificationHandler, SendPhoneVerificationHandler, VerifyEmailHandler,
    VerifyPhoneHandler,
};
use application::listeners::NotificationListener;
use async_trait::async_trait;
use bootstrap::{Infrastructure, run_server};
use domain::repositories::auth::{
    BackupCodeRepository, PasswordResetRepository, SessionRepository, WebAuthnCredentialRepository,
};
use domain::repositories::oauth::{
    AccessTokenRepository, AuthorizationCodeRepository, OAuthClientRepository,
    RefreshTokenRepository,
};
use domain::repositories::user::{
    EmailVerificationRepository, PhoneVerificationRepository, UserRepository,
};
use domain::services::auth::{TotpService, WebAuthnService};
use domain::services::oauth::OAuthService;
use domain::services::user::{EmailVerificationService, PhoneVerificationService, SmsSender};
use infrastructure::cache::{AuthCache, RedisAuthCache};
use infrastructure::events::{
    BroadcastEventPublisher, EventPublisher, EventStoreRepository, KafkaEventPublisher,
    OutboxProcessor, OutboxProcessorConfig, PostgresEventStore, PostgresEventStoreRepository,
};
use infrastructure::persistence::auth::{
    PostgresBackupCodeRepository, PostgresPasswordResetRepository, PostgresSessionRepository,
    PostgresWebAuthnCredentialRepository,
};
use infrastructure::persistence::oauth::{
    PostgresAccessTokenRepository, PostgresAuthorizationCodeRepository,
    PostgresOAuthClientRepository, PostgresRefreshTokenRepository,
};
use infrastructure::persistence::user::{
    PostgresEmailVerificationRepository, PostgresPhoneVerificationRepository,
    PostgresUserRepository,
};
use secrecy::ExposeSecret;
use adapter_minio;
use adapter_etcd;
use adapter_rabbitmq;
use adapter_alertmanager;
use infrastructure::lock::etcd_lock_service::EtcdLockService;
use domain::services::lock::LockService;

use ports::{CachePort, OutboxPort};
use tonic::transport::Server;
use tonic_reflection::server::Builder as ReflectionBuilder;

// Temporary NoOpSmsSender implementation for compilation
struct NoOpSmsSender;

#[async_trait]
impl SmsSender for NoOpSmsSender {
    async fn send_verification_code(&self, _phone: &str, _code: &str) -> errors::AppResult<()> {
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 使用 CARGO_MANIFEST_DIR 获取服务目录，支持从任意位置运行
    let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/config");
    run_server(config_dir, |infra: Infrastructure, mut server: Server| async move {
        // 从 Infrastructure 获取资源
        let pool = infra.postgres_pool();
        let token_service = infra.token_service();
        let config = infra.config();

        // 组装 Cache（依赖 CachePort trait）
        let cache: Arc<dyn CachePort> = Arc::new(infra.redis_cache());
        let auth_cache: Arc<dyn AuthCache> = Arc::new(RedisAuthCache::new(cache));

        // 组装事件存储 (持久化到 PostgreSQL)
        let event_store_publisher: Arc<dyn EventPublisher> = Arc::new(PostgresEventStore::new(pool.clone()));

        // 组装 TOTP 服务
        let totp_service = Arc::new(TotpService::new("ERP".to_string()));

        // 组装邮件客户端
        let email_cfg = config.email.as_ref()
            .ok_or_else(|| errors::AppError::internal("Email configuration is required for iam-identity (email)"))?;
        let email_config = adapter_email::EmailConfig {
            smtp_host: email_cfg.smtp_host.clone(),
            smtp_port: email_cfg.smtp_port,
            username: email_cfg.username.clone(),
            password: email_cfg.password.clone(),
            from_email: email_cfg.from_email.clone(),
            from_name: email_cfg.from_name.clone(),
            use_tls: email_cfg.use_tls,
            timeout_secs: email_cfg.timeout_secs,
        };
        let email_client = Arc::new(EmailClient::new(email_config));
        let email_sender: Arc<dyn EmailSender> = email_client;

        // 组装 Repositories (部分提前初始化，因为事件处理器依赖它们)
        let user_repo: Arc<dyn UserRepository> =
            Arc::new(PostgresUserRepository::new(pool.clone()));

        // 组装事件监听器
        let notification_listener: Arc<dyn EventPublisher> = Arc::new(NotificationListener::new(email_sender.clone()));

        // 组装 Kafka 事件发布器
        let kafka_config = config.mq.as_ref()
            .and_then(|mq| mq.kafka.as_ref())
            .ok_or_else(|| {
                errors::AppError::internal("Kafka configuration is required but not found (mq.kafka)")
            })?;
        let kafka_event_publisher = KafkaEventPublisher::new(kafka_config, "domain_events")
            .map_err(|e| errors::AppError::internal(format!("Failed to create Kafka publisher: {}", e)))?;
        let kafka_event_publisher: Arc<dyn EventPublisher> = Arc::new(kafka_event_publisher);

        // 克隆一份用于 Outbox 处理器
        let kafka_event_publisher_for_outbox = kafka_event_publisher.clone();

        // 组装 ClickHouse 事件处理器 (如果配置存在)
        let clickhouse_event_handler: Option<Arc<dyn EventPublisher>> = if let Some(clickhouse_config) = &config.clickhouse {
            use secrecy::ExposeSecret;
            let mut adapter_config = adapter_clickhouse::ClickHouseConfig::new(
                clickhouse_config.url.expose_secret(),
                &clickhouse_config.database,
            )
            .with_pool(clickhouse_config.pool_min, clickhouse_config.pool_max)
            .with_connection_timeout(std::time::Duration::from_secs(clickhouse_config.connection_timeout_secs))
            .with_idle_timeout(std::time::Duration::from_secs(clickhouse_config.idle_timeout_secs))
            .with_retry(
                clickhouse_config.retry_max_attempts,
                std::time::Duration::from_millis(clickhouse_config.retry_initial_delay_ms),
                std::time::Duration::from_millis(clickhouse_config.retry_max_delay_ms),
            )
            .with_batch(
                clickhouse_config.batch_size,
                std::time::Duration::from_secs(clickhouse_config.batch_timeout_secs),
            );

            if let Some(user) = &clickhouse_config.user {
                if let Some(password) = &clickhouse_config.password {
                    adapter_config = adapter_config.with_auth(user, password.expose_secret());
                }
            }

            let clickhouse_pool = Arc::new(adapter_clickhouse::ClickHousePool::new(adapter_config)
                .map_err(|e| errors::AppError::internal(format!("Failed to create ClickHouse pool: {}", e)))?);
            
            let business_event_repo = Arc::new(adapter_clickhouse::ClickHouseBusinessEventRepository::new(
                clickhouse_pool,
                "business_events",
            ));

            let handler = ClickHouseEventHandler::new(business_event_repo);
            Some(Arc::new(handler))
        } else {
            None
        };

        // 组装 Elasticsearch 事件处理器 (如果配置存在)
        let elasticsearch_event_handler: Option<Arc<dyn EventPublisher>> = if let Some(es_config) = &config.elasticsearch {
            use secrecy::ExposeSecret;
            let adapter_config = adapter_elasticsearch::ElasticsearchConfig::new(
                &es_config.url,
                &es_config.username,
                es_config.password.expose_secret(),
            );
            
            let es_client = Arc::new(adapter_elasticsearch::ElasticsearchClient::new(adapter_config).await
                .map_err(|e| errors::AppError::internal(format!("Failed to create Elasticsearch client: {}", e)))?);

            let es_repo = Arc::new(crate::infrastructure::persistence::user::ElasticsearchUserRepository::new(
                es_client,
                "users",
            ));

            let handler = ElasticsearchEventHandler::new(es_repo, user_repo.clone());
            Some(Arc::new(handler))
        } else {
            None
        };

        // 组装广播事件发布器（组合 EventStore, Listener, Kafka, ClickHouse, Elasticsearch）
        let mut event_publishers = vec![
            event_store_publisher,
            notification_listener,
            kafka_event_publisher,
        ];

        if let Some(handler) = clickhouse_event_handler {
            event_publishers.push(handler);
        }

        if let Some(handler) = elasticsearch_event_handler {
            event_publishers.push(handler);
        }

        let event_publisher: Arc<dyn EventPublisher> = Arc::new(BroadcastEventPublisher::new(event_publishers));

        // 密码重置配置
        let password_reset_config = config.password_reset.clone()
            .ok_or_else(|| errors::AppError::internal("Password reset configuration is required for iam-identity (password_reset)"))?;

        // 组装 Repositories（依赖 domain trait）
        let session_repo: Arc<dyn SessionRepository> =
            Arc::new(PostgresSessionRepository::new(pool.clone()));
        let backup_code_repo: Arc<dyn BackupCodeRepository> =
            Arc::new(PostgresBackupCodeRepository::new(pool.clone()));
        let password_reset_repo: Arc<dyn PasswordResetRepository> =
            Arc::new(PostgresPasswordResetRepository::new(pool.clone()));
        let webauthn_credential_repo: Arc<dyn WebAuthnCredentialRepository> =
            Arc::new(PostgresWebAuthnCredentialRepository::new(pool.clone()));

        // 组装 Unit of Work 工厂
        let uow_factory: Arc<dyn crate::domain::unit_of_work::UnitOfWorkFactory> =
            Arc::new(crate::infrastructure::persistence::postgres_unit_of_work::PostgresUnitOfWorkFactory::new(pool.clone()));


        // 组装 WebAuthn 服务
        let webauthn_cfg = config.webauthn.as_ref()
            .ok_or_else(|| errors::AppError::internal("WebAuthn configuration is required for iam-identity (webauthn)"))?;
        let rp_id = webauthn_cfg.rp_id.clone();
        let rp_origin = webauthn_cfg.rp_origin
            .parse()
            .map_err(|e| errors::AppError::internal(format!("Invalid RP origin: {}", e)))?;

        let webauthn_service = Arc::new(
            WebAuthnService::new(rp_id, rp_origin, webauthn_credential_repo)
                .map_err(|e| errors::AppError::internal(format!("Failed to create WebAuthn service: {}", e)))?,
        );

        // 组组 AuthService
        let auth_service = AuthServiceImpl::new(
            user_repo.clone(),
            session_repo,
            backup_code_repo,
            password_reset_repo.clone(),
            token_service.clone(),
            totp_service,
            webauthn_service,
            email_sender.clone(),
            auth_cache,
            event_publisher.clone(),
            uow_factory.clone(),
            config.jwt.refresh_expires_in as i64,
            password_reset_config,
        );

        // 组装 UserService
        // 组装 User 相关的 Repositories 和 Services
        let email_verification_repo: Arc<dyn EmailVerificationRepository> =
            Arc::new(PostgresEmailVerificationRepository::new(pool.clone()));
        let phone_verification_repo: Arc<dyn PhoneVerificationRepository> =
            Arc::new(PostgresPhoneVerificationRepository::new(pool.clone()));

        let email_verification_service = Arc::new(EmailVerificationService::new(
            email_verification_repo.clone(),
            user_repo.clone(),
            email_sender.clone(),
        ));

        let sms_sender = Arc::new(NoOpSmsSender);
        let phone_verification_service = Arc::new(PhoneVerificationService::new(
             phone_verification_repo.clone(),
             user_repo.clone(),
             sms_sender,
        ));

        // Handlers
        let send_email_verification_handler = Arc::new(SendEmailVerificationHandler::new(
            email_verification_service.clone(),
        ));
        let verify_email_handler = Arc::new(VerifyEmailHandler::new(
            email_verification_service.clone(),
            uow_factory.clone(),
        ));
        let send_phone_verification_handler = Arc::new(SendPhoneVerificationHandler::new(
            phone_verification_service.clone(),
        ));
        let verify_phone_handler = Arc::new(VerifyPhoneHandler::new(
            phone_verification_service.clone(),
            uow_factory.clone(),
        ));

        // 组装 Storage Service (MinIO)
        let storage_service: Option<Arc<dyn crate::domain::services::storage::StorageService>> = if let Some(minio_config) = &config.minio {
            use secrecy::ExposeSecret;
            let adapter_config = adapter_minio::MinioConfig {
                endpoint: minio_config.endpoint.clone(),
                access_key: minio_config.access_key.expose_secret().clone(),
                secret_key: minio_config.secret_key.expose_secret().clone(),
                region: minio_config.region.clone().unwrap_or_else(|| "us-east-1".to_string()),
                use_ssl: minio_config.endpoint.starts_with("https"),
                default_bucket: None,
            };

            let client = adapter_minio::MinioClient::new(adapter_config, "avatars").await
                .map_err(|e| errors::AppError::internal(format!("Failed to create MinIO client: {}", e)))?;
            
            Some(Arc::new(crate::infrastructure::storage::MinioStorageService::new(Arc::new(client))))
        } else {
            None
        };

        // 组装 Lock Service (Etcd)
        let lock_service: Option<Arc<dyn LockService>> = if let Some(etcd_config) = &config.etcd {
            use secrecy::ExposeSecret;
            let endpoints = vec![format!("{}:{}", etcd_config.host, etcd_config.port)];
            
            let adapter_config = adapter_etcd::EtcdConfig {
                endpoints,
                username: etcd_config.username.clone(),
                password: etcd_config.password.as_ref().map(|p| p.expose_secret().clone()),
                connect_timeout_secs: 5,
            };

            let client = adapter_etcd::EtcdClient::new(adapter_config).await
                .map_err(|e| errors::AppError::internal(format!("Failed to create Etcd client: {}", e)))?;
            
            let client = Arc::new(tokio::sync::Mutex::new(client));
            Some(Arc::new(EtcdLockService::new(client)))
        } else {
            None
        };

        // 组装 RabbitMQ (可选/备选)
        let _rabbitmq_client: Option<Arc<adapter_rabbitmq::RabbitMQClient>> = if let Some(mq_config) = &config.mq {
            if let Some(rmq_config) = &mq_config.rabbitmq {
                use secrecy::ExposeSecret;
                // 优先使用 connection_string，如果不存在则使用 host/port/auth 构造
                let adapter_config = if let Some(conn_str) = &rmq_config.connection_string {
                    adapter_rabbitmq::RabbitMQConfig::new(conn_str.expose_secret().clone())
                } else {
                     adapter_rabbitmq::RabbitMQConfig::from_parts(
                        &rmq_config.host,
                        rmq_config.amqp_port,
                        &rmq_config.username,
                        rmq_config.password.expose_secret(),
                    )
                };

                match adapter_rabbitmq::RabbitMQClient::new(adapter_config).await {
                    Ok(client) => {
                        info!("RabbitMQ client initialized");
                        Some(Arc::new(client))
                    },
                    Err(e) => {
                        return Err(Box::new(errors::AppError::internal(format!("Failed to create RabbitMQ client: {}", e))) as Box<dyn std::error::Error>);
                    }
                }
            } else {
                None
            }
        } else {
            None
        };
        
        // 组装 Alertmanager (可选)
        // 类似于 RabbitMQ，目前仅初始化 Client 备用
        let _alertmanager_client: Option<Arc<adapter_alertmanager::AlertmanagerClient>> = if let Some(monitoring_config) = &config.monitoring {
            if let Some(am_config) = &monitoring_config.alertmanager {
                use secrecy::ExposeSecret;
                
                let mut adapter_config = adapter_alertmanager::AlertmanagerConfig::from_host_port(
                    &am_config.host,
                    am_config.port
                );
                
                if let (Some(username), Some(password)) = (&am_config.username, &am_config.password) {
                    adapter_config = adapter_config.with_basic_auth(username, password.expose_secret());
                }

                match adapter_alertmanager::AlertmanagerClient::new(adapter_config).await {
                    Ok(client) => {
                        info!("Alertmanager client initialized");
                        Some(Arc::new(client))
                    },
                    Err(e) => {
                        error!("Failed to initialize Alertmanager client: {}", e);
                        None
                    }
                }
            } else {
                None
            }
        } else {
            None
        };

        // 组装 UserService
        let user_service = UserServiceImpl::new(
            user_repo.clone(),
            token_service.clone(),
            event_publisher.clone(),
            storage_service,
            send_email_verification_handler,
            verify_email_handler,
            send_phone_verification_handler,
            verify_phone_handler,
            lock_service,
            uow_factory.clone(),
        );

        // 组装 OAuth Repositories
        let oauth_client_repo: Arc<dyn OAuthClientRepository> =
            Arc::new(PostgresOAuthClientRepository::new(pool.clone()));
        let _authorization_code_repo: Arc<dyn AuthorizationCodeRepository> =
            Arc::new(PostgresAuthorizationCodeRepository::new(pool.clone()));
        let _access_token_repo: Arc<dyn AccessTokenRepository> =
            Arc::new(PostgresAccessTokenRepository::new(pool.clone()));
        let _refresh_token_repo: Arc<dyn RefreshTokenRepository> =
            Arc::new(PostgresRefreshTokenRepository::new(pool.clone()));

        // 组装 OAuthService
        let oauth_service = Arc::new(OAuthService::new());

        // 组装 OAuthServiceImpl
        let create_client_handler = Arc::new(CreateClientHandler::new(
            uow_factory.clone(),
            event_publisher.clone(),
        ));
        let authorize_handler = Arc::new(AuthorizeHandler::new(oauth_service.clone(), uow_factory.clone()));
        let token_handler = Arc::new(TokenHandler::new(oauth_service.clone(), uow_factory.clone()));

        let oauth_service_impl = OAuthServiceImpl::new(oauth_client_repo, oauth_service, create_client_handler, authorize_handler, token_handler, uow_factory.clone());

        // 组装 AuditService
        let event_store_repo: Arc<dyn EventStoreRepository> = Arc::new(PostgresEventStoreRepository::new(pool.clone()));
        let audit_service = AuditServiceImpl::new(event_store_repo);

        // 组装 Outbox 和后台处理器
        let outbox: Arc<dyn OutboxPort> = Arc::new(PostgresOutbox::new(pool.clone()));
        let outbox_processor = Arc::new(OutboxProcessor::new(
            outbox,
            kafka_event_publisher_for_outbox,
            OutboxProcessorConfig::default(),
        ));

        // 启动 Outbox 后台处理任务
        use tokio_util::sync::CancellationToken;
        let shutdown_token = CancellationToken::new();
        let outbox_shutdown_token = shutdown_token.clone();

        let _outbox_handle = outbox_processor.clone().start(outbox_shutdown_token);
        tracing::info!("Outbox processor started");

        // 组装 CleanupTask
        let cleanup_task = Arc::new(infrastructure::cleanup::CleanupTask::new(
            email_verification_repo.clone(),
            phone_verification_repo.clone(),
            password_reset_repo.clone(),
            Duration::from_secs(3600), // 每小时清理一次
        ));
        let cleanup_shutdown_token = shutdown_token.clone();
        let _cleanup_handle = cleanup_task.start(cleanup_shutdown_token);
        tracing::info!("Periodic cleanup task started");

        // 注册多个服务并启动
        // 构建反射服务
        let reflection_service = ReflectionBuilder::configure()
            .register_encoded_file_descriptor_set(api::grpc::auth_proto::FILE_DESCRIPTOR_SET)
            .register_encoded_file_descriptor_set(api::grpc::user_proto::FILE_DESCRIPTOR_SET)
            .register_encoded_file_descriptor_set(api::grpc::oauth_proto::FILE_DESCRIPTOR_SET)
            .register_encoded_file_descriptor_set(api::grpc::audit_proto::FILE_DESCRIPTOR_SET)
            .build_v1()
            .map_err(|e| errors::AppError::internal(format!("Failed to build reflection service: {}", e)))?;

        let router = server
            .add_service(AuthServiceServer::new(auth_service))
            .add_service(UserServiceServer::new(user_service))
            .add_service(OAuthServiceServer::new(oauth_service_impl))
            .add_service(AuditServiceServer::new(audit_service))
            .add_service(reflection_service);

        // 使用 tokio::select 等待服务器运行完成
        // 注意：run_server 会调用 serve_with_shutdown(addr, shutdown_signal())
        // 所以我们在这里只是返回 router，但我们需要在 bootstrap 结束后清理
        // 实际上 run_server 的逻辑是：
        // router.serve_with_shutdown(addr, shutdown_signal()).await?;
        // info!("Service stopped");

        // 为了在这里能清理 background tasks，我们可能需要修改 run_server 或者
        // 让 background tasks 监听同样的 shutdown_signal()。
        // 但 shutdown_signal() 返回的是一个 future，只能 await 一次? 
        // 实际上 tokio::signal 相关的 future 可以被多个地方 await 吗?
        // 不，通常是一个。

        // 方案：我们手动创建一个 shutdown 任务
        let shutdown_token_spawn = shutdown_token.clone();
        tokio::spawn(async move {
            bootstrap::shutdown_signal().await;
            tracing::info!("Shutdown signal received, cancelling background tasks...");
            shutdown_token_spawn.cancel();
        });

        Ok(router) as Result<tonic::transport::server::Router, Box<dyn std::error::Error>>
    })
    .await?;

    info!("Iam Identity Service stopped");
    Ok(())
}
