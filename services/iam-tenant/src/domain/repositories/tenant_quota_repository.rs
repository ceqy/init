#![allow(dead_code)]
use async_trait::async_trait;
use errors::AppResult;

use crate::domain::entities::{TenantId, TenantQuota, TenantQuotaId};

/// TenantQuota 仓储接口
#[async_trait]
pub trait TenantQuotaRepository: Send + Sync {
    /// 根据 ID 查找配额
    async fn find_by_id(&self, id: &TenantQuotaId) -> AppResult<Option<TenantQuota>>;

    /// 根据租户 ID 查找所有配额
    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Vec<TenantQuota>>;

    /// 根据租户 ID 和资源类型查找配额
    async fn find_by_tenant_and_resource(
        &self,
        tenant_id: &TenantId,
        resource_type: &str,
    ) -> AppResult<Option<TenantQuota>>;

    /// 保存配额
    async fn save(&self, quota: &TenantQuota) -> AppResult<()>;

    /// 更新配额
    async fn update(&self, quota: &TenantQuota) -> AppResult<()>;

    /// 删除配额
    async fn delete(&self, id: &TenantQuotaId) -> AppResult<()>;

    /// 检查配额是否存在
    async fn exists(&self, id: &TenantQuotaId) -> AppResult<bool>;

    /// 批量保存配额
    async fn save_batch(&self, quotas: &[TenantQuota]) -> AppResult<()>;

    /// 原子递增使用量，返回更新后的配额
    ///
    /// 使用数据库级别的原子操作避免 TOCTOU 竞态条件
    async fn atomic_increment(
        &self,
        tenant_id: &TenantId,
        quota_key: &str,
        amount: i64,
    ) -> AppResult<TenantQuota>;

    /// 查找超限的配额
    async fn find_exceeded(&self, tenant_id: &TenantId) -> AppResult<Vec<TenantQuota>>;

    /// 列表查询配额
    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        resource_type: Option<String>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<TenantQuota>, i64)>;
}
