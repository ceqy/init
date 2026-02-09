#![allow(dead_code)]
use crate::domain::services::lock::LockService;
use adapter_etcd::EtcdClient;
use async_trait::async_trait;
use errors::AppResult;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{debug, error};

/// Etcd 分布式锁服务
pub struct EtcdLockService {
    client: Arc<Mutex<EtcdClient>>,
}

impl EtcdLockService {
    pub fn new(client: Arc<Mutex<EtcdClient>>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl LockService for EtcdLockService {
    async fn acquire(&self, key: &str, ttl_secs: u64) -> AppResult<Option<String>> {
        debug!("Acquiring distributed lock: {}", key);
        let mut client = self.client.lock().await;

        match client.lock(key, ttl_secs as i64).await {
            Ok(lock) => {
                let token = hex::encode(lock.key());
                debug!("Distributed lock acquired: {} (token: {})", key, token);
                Ok(Some(token))
            }
            Err(e) => {
                error!("Failed to acquire distributed lock: {}", e);
                Err(e)
            }
        }
    }

    async fn release(&self, token: &str) -> AppResult<()> {
        debug!("Releasing distributed lock: {}", token);
        let key_bytes = hex::decode(token)
            .map_err(|e| errors::AppError::internal(format!("Invalid lock token: {}", e)))?;

        let mut client = self.client.lock().await;
        client.unlock_with_key(&key_bytes).await
    }
}
