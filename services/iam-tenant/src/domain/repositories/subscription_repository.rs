#![allow(dead_code)]
use async_trait::async_trait;
use errors::AppResult;

use crate::domain::entities::{Subscription, SubscriptionId, TenantId};

/// Subscription 仓储接口
#[async_trait]
pub trait SubscriptionRepository: Send + Sync {
    /// 根据 ID 查找订阅
    async fn find_by_id(&self, id: &SubscriptionId) -> AppResult<Option<Subscription>>;

    /// 根据租户 ID 查找当前订阅
    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Option<Subscription>>;

    /// 保存订阅
    async fn save(&self, subscription: &Subscription) -> AppResult<()>;

    /// 更新订阅
    async fn update(&self, subscription: &Subscription) -> AppResult<()>;

    /// 删除订阅
    async fn delete(&self, id: &SubscriptionId) -> AppResult<()>;

    /// 检查订阅是否存在
    async fn exists(&self, id: &SubscriptionId) -> AppResult<bool>;

    /// 查找即将到期的订阅（指定天数内）
    async fn find_expiring_soon(&self, days: i32) -> AppResult<Vec<Subscription>>;

    /// 查找已过期的订阅
    async fn find_expired(&self) -> AppResult<Vec<Subscription>>;

    /// 列表查询订阅
    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        plan_type: Option<String>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<Subscription>, i64)>;
}
