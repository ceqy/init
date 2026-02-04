//! Etcd 客户端

use crate::config::EtcdConfig;
use errors::{AppError, AppResult};
use etcd_client::{Client, ConnectOptions, GetOptions, PutOptions};
use std::time::Duration;
use tracing::{debug, info};

/// Etcd 客户端
pub struct EtcdClient {
    client: Client,
    config: EtcdConfig,
}

impl EtcdClient {
    /// 创建新的 Etcd 客户端
    pub async fn new(config: EtcdConfig) -> AppResult<Self> {
        let mut options = ConnectOptions::new()
            .with_connect_timeout(Duration::from_secs(config.connect_timeout_secs));

        if let (Some(user), Some(pass)) = (&config.username, &config.password) {
            options = options.with_user(user, pass);
        }

        let client = Client::connect(&config.endpoints, Some(options))
            .await
            .map_err(|e| AppError::internal(format!("Failed to connect to etcd: {}", e)))?;

        info!("Etcd client connected to: {:?}", config.endpoints);

        Ok(Self { client, config })
    }

    /// 设置键值
    pub async fn put(&mut self, key: &str, value: &str) -> AppResult<()> {
        debug!("Setting key: {}", key);

        self.client
            .put(key, value, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to put key: {}", e)))?;

        debug!("Key set successfully: {}", key);
        Ok(())
    }

    /// 设置带 TTL 的键值
    pub async fn put_with_ttl(&mut self, key: &str, value: &str, ttl_secs: i64) -> AppResult<()> {
        debug!("Setting key with TTL: {} ({}s)", key, ttl_secs);

        // 创建租约
        let lease = self
            .client
            .lease_grant(ttl_secs, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to create lease: {}", e)))?;

        let options = PutOptions::new().with_lease(lease.id());

        self.client
            .put(key, value, Some(options))
            .await
            .map_err(|e| AppError::internal(format!("Failed to put key with TTL: {}", e)))?;

        debug!("Key set with TTL successfully: {}", key);
        Ok(())
    }

    /// 获取键值
    pub async fn get(&mut self, key: &str) -> AppResult<Option<String>> {
        debug!("Getting key: {}", key);

        let response = self
            .client
            .get(key, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to get key: {}", e)))?;

        if let Some(kv) = response.kvs().first() {
            let value = kv.value_str()
                .map_err(|e| AppError::internal(format!("Invalid UTF-8 value: {}", e)))?
                .to_string();
            Ok(Some(value))
        } else {
            Ok(None)
        }
    }

    /// 获取前缀下的所有键值
    pub async fn get_prefix(&mut self, prefix: &str) -> AppResult<Vec<(String, String)>> {
        debug!("Getting keys with prefix: {}", prefix);

        let options = GetOptions::new().with_prefix();
        let response = self
            .client
            .get(prefix, Some(options))
            .await
            .map_err(|e| AppError::internal(format!("Failed to get prefix: {}", e)))?;

        let mut result = Vec::new();
        for kv in response.kvs() {
            let key = kv.key_str()
                .map_err(|e| AppError::internal(format!("Invalid UTF-8 key: {}", e)))?
                .to_string();
            let value = kv.value_str()
                .map_err(|e| AppError::internal(format!("Invalid UTF-8 value: {}", e)))?
                .to_string();
            result.push((key, value));
        }

        debug!("Found {} keys with prefix: {}", result.len(), prefix);
        Ok(result)
    }

    /// 删除键
    pub async fn delete(&mut self, key: &str) -> AppResult<bool> {
        debug!("Deleting key: {}", key);

        let response = self
            .client
            .delete(key, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to delete key: {}", e)))?;

        let deleted = response.deleted() > 0;
        debug!("Key deleted: {} ({})", key, deleted);
        Ok(deleted)
    }

    /// 获取底层客户端
    pub fn inner(&mut self) -> &mut Client {
        &mut self.client
    }

    /// 获取配置
    pub fn config(&self) -> &EtcdConfig {
        &self.config
    }
}
