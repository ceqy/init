//! Etcd 客户端

use crate::config::EtcdConfig;
use errors::{AppError, AppResult};
use etcd_client::{Client, Compare, CompareOp, ConnectOptions, GetOptions, PutOptions, Txn, TxnOp};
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
            let value = kv
                .value_str()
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
            let key = kv
                .key_str()
                .map_err(|e| AppError::internal(format!("Invalid UTF-8 key: {}", e)))?
                .to_string();
            let value = kv
                .value_str()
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

    /// 执行事务操作
    ///
    /// 事务提供原子性的多操作执行，支持条件判断
    ///
    /// # 参数
    /// - `txn`: 事务构建器
    ///
    /// # 返回
    /// 返回事务执行结果
    pub async fn transaction(&mut self, txn: Txn) -> AppResult<TxnResponse> {
        debug!("Executing transaction");

        let response = self
            .client
            .txn(txn)
            .await
            .map_err(|e| AppError::internal(format!("Failed to execute transaction: {}", e)))?;

        debug!("Transaction executed, succeeded: {}", response.succeeded());

        Ok(TxnResponse {
            succeeded: response.succeeded(),
        })
    }

    /// 创建事务构建器
    pub fn txn(&self) -> TxnBuilder {
        TxnBuilder::new()
    }
}

/// 事务响应
#[derive(Debug)]
pub struct TxnResponse {
    /// 事务是否成功（条件是否满足）
    pub succeeded: bool,
}

/// 事务构建器
#[derive(Debug, Default)]
pub struct TxnBuilder {
    conditions: Vec<Compare>,
    success_ops: Vec<TxnOp>,
    failure_ops: Vec<TxnOp>,
}

impl TxnBuilder {
    /// 创建新的事务构建器
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加条件：键存在
    pub fn when_exists(mut self, key: impl Into<Vec<u8>>) -> Self {
        self.conditions
            .push(Compare::create_revision(key, CompareOp::Greater, 0));
        self
    }

    /// 添加条件：键不存在
    pub fn when_not_exists(mut self, key: impl Into<Vec<u8>>) -> Self {
        self.conditions
            .push(Compare::create_revision(key, CompareOp::Equal, 0));
        self
    }

    /// 添加条件：键值等于指定值
    pub fn when_value_equals(mut self, key: impl Into<Vec<u8>>, value: impl Into<Vec<u8>>) -> Self {
        self.conditions
            .push(Compare::value(key, CompareOp::Equal, value));
        self
    }

    /// 添加条件：版本等于指定值
    pub fn when_version_equals(mut self, key: impl Into<Vec<u8>>, version: i64) -> Self {
        self.conditions
            .push(Compare::version(key, CompareOp::Equal, version));
        self
    }

    /// 添加条件：修改版本等于指定值
    pub fn when_mod_revision_equals(mut self, key: impl Into<Vec<u8>>, revision: i64) -> Self {
        self.conditions
            .push(Compare::mod_revision(key, CompareOp::Equal, revision));
        self
    }

    /// 条件满足时执行 PUT 操作
    pub fn then_put(mut self, key: impl Into<Vec<u8>>, value: impl Into<Vec<u8>>) -> Self {
        self.success_ops.push(TxnOp::put(key, value, None));
        self
    }

    /// 条件满足时执行 DELETE 操作
    pub fn then_delete(mut self, key: impl Into<Vec<u8>>) -> Self {
        self.success_ops.push(TxnOp::delete(key, None));
        self
    }

    /// 条件满足时执行 GET 操作
    pub fn then_get(mut self, key: impl Into<Vec<u8>>) -> Self {
        self.success_ops.push(TxnOp::get(key, None));
        self
    }

    /// 条件不满足时执行 PUT 操作
    pub fn else_put(mut self, key: impl Into<Vec<u8>>, value: impl Into<Vec<u8>>) -> Self {
        self.failure_ops.push(TxnOp::put(key, value, None));
        self
    }

    /// 条件不满足时执行 DELETE 操作
    pub fn else_delete(mut self, key: impl Into<Vec<u8>>) -> Self {
        self.failure_ops.push(TxnOp::delete(key, None));
        self
    }

    /// 条件不满足时执行 GET 操作
    pub fn else_get(mut self, key: impl Into<Vec<u8>>) -> Self {
        self.failure_ops.push(TxnOp::get(key, None));
        self
    }

    /// 构建事务
    pub fn build(self) -> Txn {
        let mut txn = Txn::new();

        if !self.conditions.is_empty() {
            txn = txn.when(self.conditions);
        }

        if !self.success_ops.is_empty() {
            txn = txn.and_then(self.success_ops);
        }

        if !self.failure_ops.is_empty() {
            txn = txn.or_else(self.failure_ops);
        }

        txn
    }
}
