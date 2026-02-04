//! Etcd 分布式锁

use crate::client::EtcdClient;
use errors::{AppError, AppResult};
use etcd_client::LockOptions;
use tracing::debug;

/// 分布式锁
pub struct DistributedLock {
    key: Vec<u8>,
}

impl EtcdClient {
    /// 获取分布式锁
    pub async fn lock(&mut self, name: &str, ttl_secs: i64) -> AppResult<DistributedLock> {
        debug!("Acquiring lock: {}", name);

        // 创建租约
        let lease = self
            .inner()
            .lease_grant(ttl_secs, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to create lease for lock: {}", e)))?;

        let options = LockOptions::new().with_lease(lease.id());

        let response = self
            .inner()
            .lock(name, Some(options))
            .await
            .map_err(|e| AppError::internal(format!("Failed to acquire lock: {}", e)))?;

        debug!("Lock acquired: {}", name);

        Ok(DistributedLock {
            key: response.key().to_vec(),
        })
    }

    /// 释放分布式锁
    pub async fn unlock(&mut self, lock: DistributedLock) -> AppResult<()> {
        debug!("Releasing lock");

        self.inner()
            .unlock(lock.key)
            .await
            .map_err(|e| AppError::internal(format!("Failed to release lock: {}", e)))?;

        debug!("Lock released");
        Ok(())
    }
}
