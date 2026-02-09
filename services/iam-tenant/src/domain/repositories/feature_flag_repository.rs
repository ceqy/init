#![allow(dead_code)]
use async_trait::async_trait;
use errors::AppResult;

use crate::domain::entities::{FeatureFlag, FeatureFlagId, TenantId};

/// FeatureFlag 仓储接口
#[async_trait]
pub trait FeatureFlagRepository: Send + Sync {
    /// 根据 ID 查找功能开关
    async fn find_by_id(&self, id: &FeatureFlagId) -> AppResult<Option<FeatureFlag>>;

    /// 根据租户 ID 查找所有功能开关
    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Vec<FeatureFlag>>;

    /// 根据租户 ID 和功能键查找功能开关
    async fn find_by_tenant_and_key(
        &self,
        tenant_id: &TenantId,
        feature_key: &str,
    ) -> AppResult<Option<FeatureFlag>>;

    /// 保存功能开关
    async fn save(&self, feature_flag: &FeatureFlag) -> AppResult<()>;

    /// 更新功能开关
    async fn update(&self, feature_flag: &FeatureFlag) -> AppResult<()>;

    /// 删除功能开关
    async fn delete(&self, id: &FeatureFlagId) -> AppResult<()>;

    /// 检查功能开关是否存在
    async fn exists(&self, id: &FeatureFlagId) -> AppResult<bool>;

    /// 批量保存功能开关
    async fn save_batch(&self, feature_flags: &[FeatureFlag]) -> AppResult<()>;

    /// 查找已启用的功能开关
    async fn find_enabled(&self, tenant_id: &TenantId) -> AppResult<Vec<FeatureFlag>>;

    /// 列表查询功能开关
    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        enabled: Option<bool>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<FeatureFlag>, i64)>;
}
