//! 租户缓存实现
//!
//! 为高频查询提供 Redis 缓存支持

use async_trait::async_trait;
use errors::AppResult;
use ports::CachePort;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

/// 租户状态缓存 key 前缀
const TENANT_STATUS_PREFIX: &str = "tenant:status:";

/// 配额缓存 key 前缀
const QUOTA_PREFIX: &str = "tenant:quota:";

/// 特性开关缓存 key 前缀
const FEATURE_FLAG_PREFIX: &str = "tenant:feature:";

/// 租户配置缓存 key 前缀
#[allow(dead_code)]
const CONFIG_PREFIX: &str = "tenant:config:";

/// 租户状态缓存 TTL（5 分钟）
const TENANT_STATUS_TTL_SECS: u64 = 300;

/// 配额缓存 TTL（1 分钟，因为配额变化频繁）
const QUOTA_TTL_SECS: u64 = 60;

/// 特性开关缓存 TTL（10 分钟，因为变化不频繁）
const FEATURE_FLAG_TTL_SECS: u64 = 600;

/// 配置缓存 TTL（10 分钟）
#[allow(dead_code)]
const CONFIG_TTL_SECS: u64 = 600;

/// 缓存的租户状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedTenantStatus {
    pub status: String,
    pub region_id: String,
    pub isolation_level: String,
    pub can_access: bool,
}

/// 缓存的配额信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedQuota {
    pub limit_value: i64,
    pub current_usage: i64,
}

/// 缓存的特性开关
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedFeatureFlag {
    pub enabled: bool,
    pub config: Option<String>,
}

/// 租户缓存 trait
#[allow(dead_code)]
#[async_trait]
pub trait TenantCache: Send + Sync {
    // ========== 租户状态缓存 ==========

    /// 缓存租户状态
    async fn cache_tenant_status(
        &self,
        tenant_id: &str,
        status: &CachedTenantStatus,
    ) -> AppResult<()>;

    /// 获取缓存的租户状态
    async fn get_tenant_status(&self, tenant_id: &str) -> AppResult<Option<CachedTenantStatus>>;

    /// 使租户状态缓存失效
    async fn invalidate_tenant_status(&self, tenant_id: &str) -> AppResult<()>;

    // ========== 配额缓存 ==========

    /// 缓存配额信息
    async fn cache_quota(
        &self,
        tenant_id: &str,
        quota_key: &str,
        quota: &CachedQuota,
    ) -> AppResult<()>;

    /// 获取缓存的配额信息
    async fn get_quota(&self, tenant_id: &str, quota_key: &str)
        -> AppResult<Option<CachedQuota>>;

    /// 使配额缓存失效
    async fn invalidate_quota(&self, tenant_id: &str, quota_key: &str) -> AppResult<()>;

    /// 使租户所有配额缓存失效
    async fn invalidate_all_quotas(&self, tenant_id: &str, quota_keys: &[String]) -> AppResult<()>;

    // ========== 特性开关缓存 ==========

    /// 缓存特性开关
    async fn cache_feature_flag(
        &self,
        tenant_id: &str,
        feature_key: &str,
        flag: &CachedFeatureFlag,
    ) -> AppResult<()>;

    /// 获取缓存的特性开关
    async fn get_feature_flag(
        &self,
        tenant_id: &str,
        feature_key: &str,
    ) -> AppResult<Option<CachedFeatureFlag>>;

    /// 使特性开关缓存失效
    async fn invalidate_feature_flag(&self, tenant_id: &str, feature_key: &str) -> AppResult<()>;

    // ========== 配置缓存 ==========

    /// 缓存租户配置
    async fn cache_config(
        &self,
        tenant_id: &str,
        config_type: &str,
        config_data: &str,
    ) -> AppResult<()>;

    /// 获取缓存的配置
    async fn get_config(&self, tenant_id: &str, config_type: &str) -> AppResult<Option<String>>;

    /// 使配置缓存失效
    async fn invalidate_config(&self, tenant_id: &str, config_type: &str) -> AppResult<()>;
}

/// Redis 租户缓存实现
pub struct RedisTenantCache {
    cache: Arc<dyn CachePort>,
}

#[allow(dead_code)]
impl RedisTenantCache {
    pub fn new(cache: Arc<dyn CachePort>) -> Self {
        Self { cache }
    }

    fn tenant_status_key(tenant_id: &str) -> String {
        format!("{}{}", TENANT_STATUS_PREFIX, tenant_id)
    }

    fn quota_key(tenant_id: &str, quota_key: &str) -> String {
        format!("{}{}:{}", QUOTA_PREFIX, tenant_id, quota_key)
    }

    fn feature_flag_key(tenant_id: &str, feature_key: &str) -> String {
        format!("{}{}:{}", FEATURE_FLAG_PREFIX, tenant_id, feature_key)
    }

    fn config_key(tenant_id: &str, config_type: &str) -> String {
        format!("{}{}:{}", CONFIG_PREFIX, tenant_id, config_type)
    }
}

#[async_trait]
impl TenantCache for RedisTenantCache {
    // ========== 租户状态缓存 ==========

    async fn cache_tenant_status(
        &self,
        tenant_id: &str,
        status: &CachedTenantStatus,
    ) -> AppResult<()> {
        let key = Self::tenant_status_key(tenant_id);
        let value = serde_json::to_string(status).map_err(|e| {
            errors::AppError::internal(format!("Failed to serialize tenant status: {}", e))
        })?;
        self.cache
            .set(&key, &value, Some(Duration::from_secs(TENANT_STATUS_TTL_SECS)))
            .await
    }

    async fn get_tenant_status(&self, tenant_id: &str) -> AppResult<Option<CachedTenantStatus>> {
        let key = Self::tenant_status_key(tenant_id);
        match self.cache.get(&key).await? {
            Some(value) => {
                let status: CachedTenantStatus = serde_json::from_str(&value).map_err(|e| {
                    errors::AppError::internal(format!("Failed to deserialize tenant status: {}", e))
                })?;
                Ok(Some(status))
            }
            None => Ok(None),
        }
    }

    async fn invalidate_tenant_status(&self, tenant_id: &str) -> AppResult<()> {
        let key = Self::tenant_status_key(tenant_id);
        self.cache.delete(&key).await
    }

    // ========== 配额缓存 ==========

    async fn cache_quota(
        &self,
        tenant_id: &str,
        quota_key: &str,
        quota: &CachedQuota,
    ) -> AppResult<()> {
        let key = Self::quota_key(tenant_id, quota_key);
        let value = serde_json::to_string(quota).map_err(|e| {
            errors::AppError::internal(format!("Failed to serialize quota: {}", e))
        })?;
        self.cache
            .set(&key, &value, Some(Duration::from_secs(QUOTA_TTL_SECS)))
            .await
    }

    async fn get_quota(
        &self,
        tenant_id: &str,
        quota_key: &str,
    ) -> AppResult<Option<CachedQuota>> {
        let key = Self::quota_key(tenant_id, quota_key);
        match self.cache.get(&key).await? {
            Some(value) => {
                let quota: CachedQuota = serde_json::from_str(&value).map_err(|e| {
                    errors::AppError::internal(format!("Failed to deserialize quota: {}", e))
                })?;
                Ok(Some(quota))
            }
            None => Ok(None),
        }
    }

    async fn invalidate_quota(&self, tenant_id: &str, quota_key: &str) -> AppResult<()> {
        let key = Self::quota_key(tenant_id, quota_key);
        self.cache.delete(&key).await
    }

    async fn invalidate_all_quotas(&self, tenant_id: &str, quota_keys: &[String]) -> AppResult<()> {
        for key in quota_keys {
            let cache_key = Self::quota_key(tenant_id, key);
            if let Err(e) = self.cache.delete(&cache_key).await {
                tracing::warn!(tenant_id = %tenant_id, quota_key = %key, error = %e, "Failed to invalidate quota cache");
            }
        }
        Ok(())
    }

    // ========== 特性开关缓存 ==========

    async fn cache_feature_flag(
        &self,
        tenant_id: &str,
        feature_key: &str,
        flag: &CachedFeatureFlag,
    ) -> AppResult<()> {
        let key = Self::feature_flag_key(tenant_id, feature_key);
        let value = serde_json::to_string(flag).map_err(|e| {
            errors::AppError::internal(format!("Failed to serialize feature flag: {}", e))
        })?;
        self.cache
            .set(&key, &value, Some(Duration::from_secs(FEATURE_FLAG_TTL_SECS)))
            .await
    }

    async fn get_feature_flag(
        &self,
        tenant_id: &str,
        feature_key: &str,
    ) -> AppResult<Option<CachedFeatureFlag>> {
        let key = Self::feature_flag_key(tenant_id, feature_key);
        match self.cache.get(&key).await? {
            Some(value) => {
                let flag: CachedFeatureFlag = serde_json::from_str(&value).map_err(|e| {
                    errors::AppError::internal(format!("Failed to deserialize feature flag: {}", e))
                })?;
                Ok(Some(flag))
            }
            None => Ok(None),
        }
    }

    async fn invalidate_feature_flag(&self, tenant_id: &str, feature_key: &str) -> AppResult<()> {
        let key = Self::feature_flag_key(tenant_id, feature_key);
        self.cache.delete(&key).await
    }

    // ========== 配置缓存 ==========

    async fn cache_config(
        &self,
        tenant_id: &str,
        config_type: &str,
        config_data: &str,
    ) -> AppResult<()> {
        let key = Self::config_key(tenant_id, config_type);
        self.cache
            .set(&key, config_data, Some(Duration::from_secs(CONFIG_TTL_SECS)))
            .await
    }

    async fn get_config(&self, tenant_id: &str, config_type: &str) -> AppResult<Option<String>> {
        let key = Self::config_key(tenant_id, config_type);
        self.cache.get(&key).await
    }

    async fn invalidate_config(&self, tenant_id: &str, config_type: &str) -> AppResult<()> {
        let key = Self::config_key(tenant_id, config_type);
        self.cache.delete(&key).await
    }
}

/// 空操作缓存实现（用于测试或禁用缓存场景）
#[allow(dead_code)]
pub struct NoOpTenantCache;

#[async_trait]
impl TenantCache for NoOpTenantCache {
    async fn cache_tenant_status(
        &self,
        _tenant_id: &str,
        _status: &CachedTenantStatus,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn get_tenant_status(&self, _tenant_id: &str) -> AppResult<Option<CachedTenantStatus>> {
        Ok(None)
    }

    async fn invalidate_tenant_status(&self, _tenant_id: &str) -> AppResult<()> {
        Ok(())
    }

    async fn cache_quota(
        &self,
        _tenant_id: &str,
        _quota_key: &str,
        _quota: &CachedQuota,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn get_quota(
        &self,
        _tenant_id: &str,
        _quota_key: &str,
    ) -> AppResult<Option<CachedQuota>> {
        Ok(None)
    }

    async fn invalidate_quota(&self, _tenant_id: &str, _quota_key: &str) -> AppResult<()> {
        Ok(())
    }

    async fn invalidate_all_quotas(&self, _tenant_id: &str, _quota_keys: &[String]) -> AppResult<()> {
        Ok(())
    }

    async fn cache_feature_flag(
        &self,
        _tenant_id: &str,
        _feature_key: &str,
        _flag: &CachedFeatureFlag,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn get_feature_flag(
        &self,
        _tenant_id: &str,
        _feature_key: &str,
    ) -> AppResult<Option<CachedFeatureFlag>> {
        Ok(None)
    }

    async fn invalidate_feature_flag(&self, _tenant_id: &str, _feature_key: &str) -> AppResult<()> {
        Ok(())
    }

    async fn cache_config(
        &self,
        _tenant_id: &str,
        _config_type: &str,
        _config_data: &str,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn get_config(&self, _tenant_id: &str, _config_type: &str) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn invalidate_config(&self, _tenant_id: &str, _config_type: &str) -> AppResult<()> {
        Ok(())
    }
}
