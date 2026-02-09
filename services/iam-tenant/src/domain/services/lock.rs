#![allow(dead_code)]
use async_trait::async_trait;
use errors::AppResult;

/// 分布式锁服务
#[async_trait]
pub trait LockService: Send + Sync {
    /// 获取锁，成功返回锁的唯一标识（Token/Key），失败返回 None
    async fn acquire(&self, key: &str, ttl_secs: u64) -> AppResult<Option<String>>;

    /// 释放锁，需要提供锁标识
    async fn release(&self, token: &str) -> AppResult<()>;
}
