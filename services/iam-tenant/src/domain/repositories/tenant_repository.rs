#![allow(dead_code)]
// services/iam-tenant/src/domain/repositories/tenant_repository.rs

use async_trait::async_trait;
use errors::AppResult;
use uuid::Uuid;

use crate::domain::entities::{Tenant, TenantId, TenantStatus};

/// 租户仓储接口
#[async_trait]
pub trait TenantRepository: Send + Sync {
    /// 根据 ID 查找租户
    async fn find_by_id(&self, id: &TenantId) -> AppResult<Option<Tenant>>;

    /// 根据 slug 查找租户
    async fn find_by_slug(&self, slug: &str) -> AppResult<Option<Tenant>>;

    /// 根据域名查找租户
    async fn find_by_domain(&self, domain: &str) -> AppResult<Option<Tenant>>;

    /// 保存租户
    async fn save(&self, tenant: &Tenant) -> AppResult<()>;

    /// 更新租户
    async fn update(&self, tenant: &Tenant) -> AppResult<()>;

    /// 删除租户
    async fn delete(&self, id: &TenantId) -> AppResult<()>;

    /// 检查租户是否存在
    async fn exists(&self, id: &TenantId) -> AppResult<bool>;

    /// 检查 slug 是否存在
    async fn slug_exists(&self, slug: &str) -> AppResult<bool>;

    /// 检查域名是否存在
    async fn domain_exists(&self, domain: &str) -> AppResult<bool>;

    /// 根据状态查询租户列表
    async fn find_by_status(&self, status: TenantStatus, limit: i64, offset: i64) -> AppResult<Vec<Tenant>>;

    /// 根据区域查询租户列表
    async fn find_by_region(&self, region_id: Uuid, limit: i64, offset: i64) -> AppResult<Vec<Tenant>>;

    /// 根据父租户查询子租户
    async fn find_children(&self, parent_id: &TenantId) -> AppResult<Vec<Tenant>>;

    /// 查询所有租户（分页）
    async fn list(&self, limit: i64, offset: i64) -> AppResult<Vec<Tenant>>;

    /// 统计租户总数
    async fn count(&self) -> AppResult<i64>;

    /// 统计指定状态的租户数
    async fn count_by_status(&self, status: TenantStatus) -> AppResult<i64>;

    /// 根据多个 ID 批量查询租户
    async fn find_by_ids(&self, ids: &[TenantId]) -> AppResult<Vec<Tenant>> {
        let mut results = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(tenant) = self.find_by_id(id).await? {
                results.push(tenant);
            }
        }
        Ok(results)
    }
}
