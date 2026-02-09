#![allow(dead_code)]
use async_trait::async_trait;
use common::UserId;
use errors::AppResult;

use crate::domain::entities::{TenantAdmin, TenantAdminId, TenantId};

/// TenantAdmin 仓储接口
#[async_trait]
pub trait TenantAdminRepository: Send + Sync {
    /// 根据 ID 查找租户管理员
    async fn find_by_id(&self, id: &TenantAdminId) -> AppResult<Option<TenantAdmin>>;

    /// 根据租户 ID 查找所有管理员
    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Vec<TenantAdmin>>;

    /// 根据用户 ID 查找所有管理的租户
    async fn find_by_user_id(&self, user_id: &UserId) -> AppResult<Vec<TenantAdmin>>;

    /// 根据租户 ID 和用户 ID 查找管理员关系
    async fn find_by_tenant_and_user(
        &self,
        tenant_id: &TenantId,
        user_id: &UserId,
    ) -> AppResult<Option<TenantAdmin>>;

    /// 保存租户管理员
    async fn save(&self, admin: &TenantAdmin) -> AppResult<()>;

    /// 更新租户管理员
    async fn update(&self, admin: &TenantAdmin) -> AppResult<()>;

    /// 删除租户管理员
    async fn delete(&self, id: &TenantAdminId) -> AppResult<()>;

    /// 检查租户管理员是否存在
    async fn exists(&self, id: &TenantAdminId) -> AppResult<bool>;

    /// 检查用户是否是租户管理员
    async fn is_admin(&self, tenant_id: &TenantId, user_id: &UserId) -> AppResult<bool>;

    /// 列表查询租户管理员
    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        user_id: Option<UserId>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<TenantAdmin>, i64)>;
}
