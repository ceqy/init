#![allow(dead_code)]
use async_trait::async_trait;
use errors::AppResult;

use crate::domain::entities::{TenantConfig, TenantConfigId, TenantId};

/// TenantConfig 仓储接口
#[async_trait]
pub trait TenantConfigRepository: Send + Sync {
    /// 根据 ID 查找配置
    async fn find_by_id(&self, id: &TenantConfigId) -> AppResult<Option<TenantConfig>>;

    /// 根据租户 ID 查找所有配置
    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Vec<TenantConfig>>;

    /// 根据租户 ID 和配置键查找配置
    async fn find_by_tenant_and_key(
        &self,
        tenant_id: &TenantId,
        config_key: &str,
    ) -> AppResult<Option<TenantConfig>>;

    /// 保存配置
    async fn save(&self, config: &TenantConfig) -> AppResult<()>;

    /// 更新配置
    async fn update(&self, config: &TenantConfig) -> AppResult<()>;

    /// 删除配置
    async fn delete(&self, id: &TenantConfigId) -> AppResult<()>;

    /// 检查配置是否存在
    async fn exists(&self, id: &TenantConfigId) -> AppResult<bool>;

    /// 批量保存配置
    async fn save_batch(&self, configs: &[TenantConfig]) -> AppResult<()>;

    /// 列表查询配置
    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        config_key: Option<String>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<TenantConfig>, i64)>;
}
