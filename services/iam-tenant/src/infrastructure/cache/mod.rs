//! 缓存实现
//!
//! 为高频查询提供 Redis 缓存支持

pub mod tenant_cache;

pub use tenant_cache::{
    CachedFeatureFlag, CachedQuota, CachedTenantStatus, RedisTenantCache, TenantCache,
};
