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

        // 使用 Etcd adapter 的 lock 方法
        // 这里需要注意，adapter 的 lock 方法如果获取不到锁可能会报错或阻塞？
        // adapter 的 implementation: self.inner().lock(...).await
        // etcd_client::Client::lock 也是阻塞等待直到获取锁。
        // 如果这里需要"非阻塞尝试"，etcd adapter 需要支持 try_lock（使用 txn）。
        // 假设当前场景（注册）可以阻塞等待一小会儿。
        // 为了避免无限等待，我们可能应该在 adapter 层也可以加上 timeout。
        // 但目前先直接调用。

        match client.lock(key, ttl_secs as i64).await {
            Ok(lock) => {
                // 将 Vec<u8> key 转换为 String token
                // 分布式锁的 key 通常是 unicode 安全的吗？ etcd key 是 bytes.
                // 我们可以用 hex encoding 或 base64 来保证安全传输。
                // 也可以假设它是 utf8 (etcd client 通常处理 utf8 key).
                // LockResponse::key() 返回的是 &[u8].

                let token = hex::encode(lock.key());
                debug!("Distributed lock acquired: {} (token: {})", key, token);
                Ok(Some(token))
            }
            Err(e) => {
                error!("Failed to acquire distributed lock: {}", e);
                // 这里如果是因为竞争失败（etcd lock 应该是排队的），还是连接错误？
                // 暂时返回 Err，也可以视情况返回 Ok(None)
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
