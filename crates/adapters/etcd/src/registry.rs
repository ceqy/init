//! 服务注册模块
//!
//! 提供服务注册到 etcd 的功能：
//! - 服务实例注册（带租约）
//! - 心跳续约
//! - 服务注销

use crate::EtcdClient;
use errors::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

/// 服务实例信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInstance {
    /// 实例唯一 ID
    pub id: String,
    /// 服务名称
    pub name: String,
    /// 主机地址
    pub host: String,
    /// gRPC 端口
    pub port: u16,
    /// 健康检查端口（通常是 gRPC 端口 + 1000）
    pub health_port: u16,
    /// 服务状态
    pub status: ServiceStatus,
    /// 元数据
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    /// 注册时间
    pub registered_at: chrono::DateTime<chrono::Utc>,
}

/// 服务状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStatus {
    /// 健康
    Healthy,
    /// 不健康
    Unhealthy,
    /// 启动中
    Starting,
    /// 停止中
    Stopping,
}

impl Default for ServiceStatus {
    fn default() -> Self {
        Self::Starting
    }
}

/// 服务注册配置
#[derive(Debug, Clone)]
pub struct RegistryConfig {
    /// 服务键前缀
    pub prefix: String,
    /// 租约 TTL（秒）
    pub lease_ttl: i64,
    /// 心跳间隔（秒）
    pub heartbeat_interval: u64,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        Self {
            prefix: "/services".to_string(),
            lease_ttl: 30,
            heartbeat_interval: 10,
        }
    }
}

impl RegistryConfig {
    /// 创建新配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置前缀
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// 设置租约 TTL
    pub fn with_lease_ttl(mut self, ttl: i64) -> Self {
        self.lease_ttl = ttl;
        self
    }

    /// 设置心跳间隔
    pub fn with_heartbeat_interval(mut self, interval: u64) -> Self {
        self.heartbeat_interval = interval;
        self
    }
}

/// 服务注册器
pub struct ServiceRegistry {
    client: Arc<RwLock<EtcdClient>>,
    config: RegistryConfig,
    /// 当前注册的实例
    instance: Arc<RwLock<Option<ServiceInstance>>>,
    /// 租约 ID
    lease_id: Arc<RwLock<Option<i64>>>,
    /// 停止信号发送器
    stop_tx: Arc<RwLock<Option<mpsc::Sender<()>>>>,
}

impl ServiceRegistry {
    /// 创建服务注册器
    pub fn new(client: EtcdClient, config: RegistryConfig) -> Self {
        Self {
            client: Arc::new(RwLock::new(client)),
            config,
            instance: Arc::new(RwLock::new(None)),
            lease_id: Arc::new(RwLock::new(None)),
            stop_tx: Arc::new(RwLock::new(None)),
        }
    }

    /// 使用默认配置创建
    pub fn with_default_config(client: EtcdClient) -> Self {
        Self::new(client, RegistryConfig::default())
    }

    /// 注册服务实例
    pub async fn register(&self, mut instance: ServiceInstance) -> AppResult<()> {
        let mut client = self.client.write().await;

        // 1. 创建租约
        let lease = client
            .inner()
            .lease_grant(self.config.lease_ttl, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to create lease: {}", e)))?;

        let lease_id = lease.id();
        info!(
            lease_id,
            ttl = self.config.lease_ttl,
            "Created lease for service registration"
        );

        // 2. 更新注册时间
        instance.registered_at = chrono::Utc::now();

        // 3. 构建键
        let key = format!(
            "{}/{}/instances/{}",
            self.config.prefix, instance.name, instance.id
        );

        // 4. 序列化实例信息
        let value = serde_json::to_string(&instance)
            .map_err(|e| AppError::internal(format!("Failed to serialize instance: {}", e)))?;

        // 5. 写入 etcd（带租约）
        let options = etcd_client::PutOptions::new().with_lease(lease_id);
        client
            .inner()
            .put(key.as_bytes(), value.as_bytes(), Some(options))
            .await
            .map_err(|e| AppError::internal(format!("Failed to register service: {}", e)))?;

        info!(
            service = %instance.name,
            instance_id = %instance.id,
            host = %instance.host,
            port = instance.port,
            key = %key,
            "Service registered"
        );

        // 6. 保存状态
        *self.instance.write().await = Some(instance.clone());
        *self.lease_id.write().await = Some(lease_id);

        // 7. 启动心跳任务
        drop(client); // 释放写锁
        self.start_heartbeat().await?;

        Ok(())
    }

    /// 启动心跳续约任务
    async fn start_heartbeat(&self) -> AppResult<()> {
        let lease_id = self
            .lease_id
            .read()
            .await
            .ok_or_else(|| AppError::internal("No lease to keep alive"))?;

        let (stop_tx, mut stop_rx) = mpsc::channel::<()>(1);
        *self.stop_tx.write().await = Some(stop_tx);

        let client = self.client.clone();
        let interval = Duration::from_secs(self.config.heartbeat_interval);
        let instance = self.instance.clone();
        let lease_id_holder = self.lease_id.clone();
        let config = self.config.clone();

        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            ticker.tick().await; // 跳过第一次立即触发

            // 在循环外创建 keep-alive 流，循环内复用
            let mut keeper_and_stream: Option<(
                etcd_client::LeaseKeeper,
                etcd_client::LeaseKeepAliveStream,
            )> = None;
            let mut current_lease_id = lease_id;

            loop {
                tokio::select! {
                    _ = stop_rx.recv() => {
                        info!("Heartbeat task stopped");
                        break;
                    }
                    _ = ticker.tick() => {
                        // 如果没有 keeper/stream，创建一个
                        if keeper_and_stream.is_none() {
                            let mut c = client.write().await;
                            match c.inner().lease_keep_alive(current_lease_id).await {
                                Ok(ks) => {
                                    keeper_and_stream = Some(ks);
                                }
                                Err(e) => {
                                    error!("Failed to create keep alive stream: {}", e);
                                    // 尝试重新注册
                                    if let Err(re) = Self::re_register(
                                        &mut c, &config, &instance, &lease_id_holder,
                                        &mut current_lease_id, &mut keeper_and_stream,
                                    ).await {
                                        error!("Re-registration failed: {}", re);
                                    }
                                    continue;
                                }
                            }
                        }

                        // 复用已有的 keeper 发送心跳
                        if let Some((ref mut keeper, ref mut stream)) = keeper_and_stream {
                            if let Err(e) = keeper.keep_alive().await {
                                warn!("Failed to send keep alive: {}", e);
                                keeper_and_stream = None; // 流已断，下次重建
                                continue;
                            }
                            match stream.message().await {
                                Ok(Some(resp)) => {
                                    if resp.ttl() == 0 {
                                        warn!("Lease expired (TTL=0), attempting re-registration");
                                        keeper_and_stream = None;
                                        let mut c = client.write().await;
                                        if let Err(re) = Self::re_register(
                                            &mut c, &config, &instance, &lease_id_holder,
                                            &mut current_lease_id, &mut keeper_and_stream,
                                        ).await {
                                            error!("Re-registration failed: {}", re);
                                        }
                                    } else {
                                        debug!(
                                            lease_id = current_lease_id,
                                            ttl = resp.ttl(),
                                            "Lease renewed"
                                        );
                                    }
                                }
                                Ok(None) => {
                                    warn!("Keep alive stream ended, will recreate");
                                    keeper_and_stream = None;
                                }
                                Err(e) => {
                                    warn!("Failed to receive keep alive response: {}", e);
                                    keeper_and_stream = None;
                                }
                            }
                        }
                    }
                }
            }
        });

        info!(
            interval_secs = self.config.heartbeat_interval,
            "Heartbeat task started"
        );

        Ok(())
    }

    /// 重新注册服务（在心跳任务内部调用）
    async fn re_register(
        client: &mut EtcdClient,
        config: &RegistryConfig,
        instance_holder: &Arc<RwLock<Option<ServiceInstance>>>,
        lease_id_holder: &Arc<RwLock<Option<i64>>>,
        current_lease_id: &mut i64,
        keeper_and_stream: &mut Option<(
            etcd_client::LeaseKeeper,
            etcd_client::LeaseKeepAliveStream,
        )>,
    ) -> AppResult<()> {
        let inst = instance_holder.read().await.clone()
            .ok_or_else(|| AppError::internal("No instance to re-register"))?;

        // 创建新租约
        let lease = client
            .inner()
            .lease_grant(config.lease_ttl, None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to create lease for re-registration: {}", e)))?;

        let new_lease_id = lease.id();

        // 重新写入 etcd
        let key = format!(
            "{}/{}/instances/{}",
            config.prefix, inst.name, inst.id
        );
        let value = serde_json::to_string(&inst)
            .map_err(|e| AppError::internal(format!("Failed to serialize instance: {}", e)))?;

        let options = etcd_client::PutOptions::new().with_lease(new_lease_id);
        client
            .inner()
            .put(key.as_bytes(), value.as_bytes(), Some(options))
            .await
            .map_err(|e| AppError::internal(format!("Failed to re-register service: {}", e)))?;

        // 更新状态
        *current_lease_id = new_lease_id;
        *lease_id_holder.write().await = Some(new_lease_id);

        // 创建新的 keep-alive 流
        match client.inner().lease_keep_alive(new_lease_id).await {
            Ok(ks) => {
                *keeper_and_stream = Some(ks);
            }
            Err(e) => {
                warn!("Failed to create keep alive stream after re-registration: {}", e);
                *keeper_and_stream = None;
            }
        }

        info!(
            service = %inst.name,
            new_lease_id,
            "Service re-registered after lease expiry"
        );

        Ok(())
    }

    /// 注销服务
    pub async fn deregister(&self) -> AppResult<()> {
        // 1. 停止心跳
        if let Some(stop_tx) = self.stop_tx.write().await.take() {
            let _ = stop_tx.send(()).await;
        }

        // 2. 获取实例信息
        let instance = self.instance.read().await.clone();
        let lease_id = *self.lease_id.read().await;

        if let (Some(instance), Some(lease_id)) = (instance, lease_id) {
            let mut client = self.client.write().await;

            // 3. 删除键
            let key = format!(
                "{}/{}/instances/{}",
                self.config.prefix, instance.name, instance.id
            );

            let _ = client.inner().delete(key.as_bytes(), None).await;

            // 4. 撤销租约
            if let Err(e) = client.inner().lease_revoke(lease_id).await {
                warn!("Failed to revoke lease: {}", e);
            }

            info!(
                service = %instance.name,
                instance_id = %instance.id,
                "Service deregistered"
            );
        }

        // 5. 清理状态
        *self.instance.write().await = None;
        *self.lease_id.write().await = None;

        Ok(())
    }

    /// 更新服务状态
    pub async fn update_status(&self, status: ServiceStatus) -> AppResult<()> {
        let mut instance = self
            .instance
            .write()
            .await;

        if let Some(ref mut inst) = *instance {
            inst.status = status;

            let mut client = self.client.write().await;
            let lease_id = self
                .lease_id
                .read()
                .await
                .ok_or_else(|| AppError::internal("No active lease"))?;

            let key = format!(
                "{}/{}/instances/{}",
                self.config.prefix, inst.name, inst.id
            );

            let value = serde_json::to_string(&*inst)
                .map_err(|e| AppError::internal(format!("Failed to serialize instance: {}", e)))?;

            let options = etcd_client::PutOptions::new().with_lease(lease_id);
            client
                .inner()
                .put(key.as_bytes(), value.as_bytes(), Some(options))
                .await
                .map_err(|e| AppError::internal(format!("Failed to update status: {}", e)))?;

            info!(
                service = %inst.name,
                status = ?status,
                "Service status updated"
            );
        }

        Ok(())
    }

    /// 获取当前实例信息
    pub async fn current_instance(&self) -> Option<ServiceInstance> {
        self.instance.read().await.clone()
    }
}

impl ServiceInstance {
    /// 创建新的服务实例
    pub fn new(name: impl Into<String>, host: impl Into<String>, port: u16) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        Self {
            id,
            name: name.into(),
            host: host.into(),
            port,
            health_port: port + 1000,
            status: ServiceStatus::Starting,
            metadata: HashMap::new(),
            registered_at: chrono::Utc::now(),
        }
    }

    /// 设置实例 ID
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    /// 设置健康检查端口
    pub fn with_health_port(mut self, port: u16) -> Self {
        self.health_port = port;
        self
    }

    /// 添加元数据
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// 获取 gRPC 端点地址
    pub fn endpoint(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }

    /// 获取健康检查端点
    pub fn health_endpoint(&self) -> String {
        format!("http://{}:{}", self.host, self.health_port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_instance_new() {
        let instance = ServiceInstance::new("test-service", "127.0.0.1", 50051);
        assert_eq!(instance.name, "test-service");
        assert_eq!(instance.host, "127.0.0.1");
        assert_eq!(instance.port, 50051);
        assert_eq!(instance.health_port, 51051);
        assert_eq!(instance.status, ServiceStatus::Starting);
    }

    #[test]
    fn test_service_instance_endpoint() {
        let instance = ServiceInstance::new("test", "192.168.1.10", 8080);
        assert_eq!(instance.endpoint(), "http://192.168.1.10:8080");
        assert_eq!(instance.health_endpoint(), "http://192.168.1.10:9080");
    }

    #[test]
    fn test_service_instance_with_metadata() {
        let instance = ServiceInstance::new("test", "localhost", 8080)
            .with_metadata("version", "1.0.0")
            .with_metadata("region", "cn-east");

        assert_eq!(instance.metadata.get("version"), Some(&"1.0.0".to_string()));
        assert_eq!(instance.metadata.get("region"), Some(&"cn-east".to_string()));
    }

    #[test]
    fn test_registry_config_default() {
        let config = RegistryConfig::default();
        assert_eq!(config.prefix, "/services");
        assert_eq!(config.lease_ttl, 30);
        assert_eq!(config.heartbeat_interval, 10);
    }

    #[test]
    fn test_service_status_serialization() {
        let status = ServiceStatus::Healthy;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"healthy\"");

        let deserialized: ServiceStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, ServiceStatus::Healthy);
    }
}
