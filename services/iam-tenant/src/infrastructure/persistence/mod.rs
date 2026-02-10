//! 持久化层实现

mod postgres_feature_flag_repository;
mod postgres_subscription_repository;
mod postgres_tenant_config_repository;
mod postgres_tenant_quota_repository;
mod postgres_tenant_repository;

// 租户管理员持久化
mod postgres_tenant_admin_repository;

// 事务感知 Repository
pub mod tx_repositories;

// Unit of Work
pub mod postgres_unit_of_work;

pub use postgres_unit_of_work::{PostgresUnitOfWork, PostgresUnitOfWorkFactory};

pub use postgres_feature_flag_repository::PostgresFeatureFlagRepository;
pub use postgres_subscription_repository::PostgresSubscriptionRepository;
pub use postgres_tenant_admin_repository::PostgresTenantAdminRepository;
pub use postgres_tenant_config_repository::PostgresTenantConfigRepository;
pub use postgres_tenant_quota_repository::PostgresTenantQuotaRepository;
pub use postgres_tenant_repository::PostgresTenantRepository;
