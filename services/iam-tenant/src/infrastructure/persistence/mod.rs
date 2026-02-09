//! 持久化层实现

mod postgres_feature_flag_repository;
mod postgres_subscription_repository;
mod postgres_tenant_config_repository;
mod postgres_tenant_quota_repository;
mod postgres_tenant_repository;

// 租户管理员持久化（尚未接入 gRPC，保留实现）
#[allow(dead_code)]
mod postgres_tenant_admin_repository;

pub use postgres_feature_flag_repository::PostgresFeatureFlagRepository;
pub use postgres_subscription_repository::PostgresSubscriptionRepository;
pub use postgres_tenant_config_repository::PostgresTenantConfigRepository;
pub use postgres_tenant_quota_repository::PostgresTenantQuotaRepository;
pub use postgres_tenant_repository::PostgresTenantRepository;
