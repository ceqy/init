#![allow(dead_code)]
//! Unit of Work 模式
//!
//! 提供跨多个 Repository 的事务协调能力，确保操作的原子性。

use async_trait::async_trait;
use errors::AppResult;

use crate::domain::repositories::{
    FeatureFlagRepository, SubscriptionRepository, TenantAdminRepository,
    TenantConfigRepository, TenantQuotaRepository, TenantRepository,
};

/// Unit of Work trait
///
/// 协调多个 Repository 在同一事务中的操作。
///
/// # 使用示例
///
/// ```ignore
/// let uow = uow_factory.begin().await?;
///
/// // 所有操作在同一事务中
/// uow.tenants().save(&tenant).await?;
/// uow.subscriptions().save(&subscription).await?;
///
/// // 提交事务
/// uow.commit().await?;
/// ```
#[async_trait]
pub trait UnitOfWork: Send + Sync {
    /// 获取租户 Repository
    fn tenants(&self) -> &dyn TenantRepository;

    /// 获取订阅 Repository
    fn subscriptions(&self) -> &dyn SubscriptionRepository;

    /// 获取配额 Repository
    fn quotas(&self) -> &dyn TenantQuotaRepository;

    /// 获取功能开关 Repository
    fn feature_flags(&self) -> &dyn FeatureFlagRepository;

    /// 获取租户配置 Repository
    fn configs(&self) -> &dyn TenantConfigRepository;

    /// 获取租户管理员 Repository
    fn tenant_admins(&self) -> &dyn TenantAdminRepository;

    /// 提交事务
    async fn commit(self: Box<Self>) -> AppResult<()>;

    /// 回滚事务
    async fn rollback(self: Box<Self>) -> AppResult<()>;
}

/// Unit of Work 工厂 trait
#[async_trait]
pub trait UnitOfWorkFactory: Send + Sync {
    /// 开始新的事务
    async fn begin(&self) -> AppResult<Box<dyn UnitOfWork>>;
}
