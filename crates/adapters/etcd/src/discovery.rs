//! 服务发现模块
//!
//! 提供从 etcd 发现服务的功能：
//! - 获取服务所有实例
//! - Watch 服务变更
//! - 本地缓存 + 自动更新
//! - 负载均衡策略

use crate::registry::{ServiceInstance, ServiceStatus};
use crate::watch::{WatchEvent, WatchEventType, WatchHandle};
use crate::EtcdClient;
use errors::AppResult;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, info, warn};

/// 服务发现配置
#[derive(Debug, Clone)]
pub struct DiscoveryConfig {
    /// 服务键前缀
    pub prefix: String,
    /// 是否只返回健康实例
    pub healthy_only: bool,
}

impl Default for DiscoveryConfig {
    fn default() -> Self {
        Self {
            prefix: "/services".to_string(),
            healthy_only: true,
        }
    }
}

impl DiscoveryConfig {
    /// 创建新配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置前缀
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// 设置是否只返回健康实例
    pub fn with_healthy_only(mut self, healthy_only: bool) -> Self {
        self.healthy_only = healthy_only;
        self
    }
}

/// 负载均衡策略
#[derive(Debug, Clone, Copy, Default)]
pub enum LoadBalanceStrategy {
    /// 轮询
    #[default]
    RoundRobin,
    /// 随机
    Random,
    /// 第一个可用
    First,
}

/// 服务发现器
pub struct ServiceDiscovery {
    client: Arc<RwLock<EtcdClient>>,
    config: DiscoveryConfig,
    /// 服务实例缓存: service_name -> instances
    cache: Arc<RwLock<HashMap<String, Vec<ServiceInstance>>>>,
    /// 轮询计数器: service_name -> counter
    round_robin_counters: Arc<RwLock<HashMap<String, AtomicUsize>>>,
    /// Watch 句柄
    watch_handles: Arc<RwLock<HashMap<String, WatchHandle>>>,
    /// 负载均衡策略
    lb_strategy: LoadBalanceStrategy,
}

impl ServiceDiscovery {
    /// 创建服务发现器
    pub fn new(client: EtcdClient, config: DiscoveryConfig) -> Self {
        Self {
            client: Arc::new(RwLock::new(client)),
            config,
            cache: Arc::new(RwLock::new(HashMap::new())),
            round_robin_counters: Arc::new(RwLock::new(HashMap::new())),
            watch_handles: Arc::new(RwLock::new(HashMap::new())),
            lb_strategy: LoadBalanceStrategy::default(),
        }
    }

    /// 使用默认配置创建
    pub fn with_default_config(client: EtcdClient) -> Self {
        Self::new(client, DiscoveryConfig::default())
    }

    /// 设置负载均衡策略
    pub fn with_load_balance(mut self, strategy: LoadBalanceStrategy) -> Self {
        self.lb_strategy = strategy;
        self
    }

    /// 获取服务的所有实例
    pub async fn get_instances(&self, service_name: &str) -> AppResult<Vec<ServiceInstance>> {
        // 先检查缓存
        {
            let cache = self.cache.read().await;
            if let Some(instances) = cache.get(service_name) {
                return Ok(self.filter_instances(instances.clone()));
            }
        }

        // 缓存未命中，从 etcd 获取
        self.refresh_service(service_name).await?;

        let cache = self.cache.read().await;
        Ok(cache
            .get(service_name)
            .map(|i| self.filter_instances(i.clone()))
            .unwrap_or_default())
    }

    /// 获取单个服务实例（根据负载均衡策略）
    pub async fn get_instance(&self, service_name: &str) -> AppResult<Option<ServiceInstance>> {
        let instances = self.get_instances(service_name).await?;

        if instances.is_empty() {
            return Ok(None);
        }

        let instance = match self.lb_strategy {
            LoadBalanceStrategy::RoundRobin => {
                let mut counters = self.round_robin_counters.write().await;
                let counter = counters
                    .entry(service_name.to_string())
                    .or_insert_with(|| AtomicUsize::new(0));
                let idx = counter.fetch_add(1, Ordering::Relaxed) % instances.len();
                instances.get(idx).cloned()
            }
            LoadBalanceStrategy::Random => {
                use std::time::{SystemTime, UNIX_EPOCH};
                let seed = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("System time before UNIX epoch")
                    .subsec_nanos() as usize;
                let idx = seed % instances.len();
                instances.get(idx).cloned()
            }
            LoadBalanceStrategy::First => instances.first().cloned(),
        };

        Ok(instance)
    }

    /// 获取服务端点（便捷方法）
    pub async fn get_endpoint(&self, service_name: &str) -> AppResult<Option<String>> {
        Ok(self
            .get_instance(service_name)
            .await?
            .map(|i| i.endpoint()))
    }

    /// 从 etcd 刷新服务实例
    pub async fn refresh_service(&self, service_name: &str) -> AppResult<()> {
        let prefix = format!("{}/{}/instances/", self.config.prefix, service_name);

        let mut client = self.client.write().await;
        let kvs = client.get_prefix(&prefix).await?;

        let mut instances = Vec::new();
        for (key, value) in kvs {
            match serde_json::from_str::<ServiceInstance>(&value) {
                Ok(instance) => {
                    debug!(
                        service = %service_name,
                        instance_id = %instance.id,
                        host = %instance.host,
                        port = instance.port,
                        "Discovered service instance"
                    );
                    instances.push(instance);
                }
                Err(e) => {
                    warn!(
                        key = %key,
                        error = %e,
                        "Failed to parse service instance"
                    );
                }
            }
        }

        info!(
            service = %service_name,
            count = instances.len(),
            "Refreshed service instances"
        );

        let mut cache = self.cache.write().await;
        cache.insert(service_name.to_string(), instances);

        Ok(())
    }

    /// 刷新所有已缓存的服务
    pub async fn refresh_all(&self) -> AppResult<()> {
        let services: Vec<String> = {
            let cache = self.cache.read().await;
            cache.keys().cloned().collect()
        };

        for service in services {
            if let Err(e) = self.refresh_service(&service).await {
                warn!(service = %service, error = %e, "Failed to refresh service");
            }
        }

        Ok(())
    }

    /// 开始监听服务变更
    pub async fn watch_service(&self, service_name: &str) -> AppResult<()> {
        // 检查是否已经在监听
        {
            let handles = self.watch_handles.read().await;
            if handles.contains_key(service_name) {
                debug!(service = %service_name, "Already watching service");
                return Ok(());
            }
        }

        let prefix = format!("{}/{}/instances/", self.config.prefix, service_name);
        let (event_tx, mut event_rx) = mpsc::channel::<WatchEvent>(100);

        let mut client = self.client.write().await;
        let handle = client.watch_prefix(&prefix, event_tx).await?;

        // 保存 handle
        {
            let mut handles = self.watch_handles.write().await;
            handles.insert(service_name.to_string(), handle);
        }

        // 启动事件处理任务
        let cache = self.cache.clone();
        let service_name_owned = service_name.to_string();
        let service_name_for_log = service_name.to_string();

        tokio::spawn(async move {
            while let Some(event) = event_rx.recv().await {
                match event.event_type {
                    WatchEventType::Put => {
                        if let Some(value) = &event.value {
                            match serde_json::from_str::<ServiceInstance>(value) {
                                Ok(instance) => {
                                    let mut cache = cache.write().await;
                                    let instances =
                                        cache.entry(service_name_owned.clone()).or_insert_with(Vec::new);

                                    // 更新或添加实例
                                    if let Some(pos) =
                                        instances.iter().position(|i| i.id == instance.id)
                                    {
                                        instances[pos] = instance.clone();
                                        info!(
                                            service = %service_name_owned,
                                            instance_id = %instance.id,
                                            "Service instance updated"
                                        );
                                    } else {
                                        instances.push(instance.clone());
                                        info!(
                                            service = %service_name_owned,
                                            instance_id = %instance.id,
                                            host = %instance.host,
                                            port = instance.port,
                                            "New service instance discovered"
                                        );
                                    }
                                }
                                Err(e) => {
                                    warn!(
                                        key = %event.key,
                                        error = %e,
                                        "Failed to parse service instance from watch event"
                                    );
                                }
                            }
                        }
                    }
                    WatchEventType::Delete => {
                        // 从键中提取实例 ID
                        let instance_id = event
                            .key
                            .rsplit('/')
                            .next()
                            .unwrap_or_default()
                            .to_string();

                        let mut cache = cache.write().await;
                        if let Some(instances) = cache.get_mut(&service_name_owned) {
                            if let Some(pos) = instances.iter().position(|i| i.id == instance_id) {
                                let removed = instances.remove(pos);
                                info!(
                                    service = %service_name_owned,
                                    instance_id = %removed.id,
                                    host = %removed.host,
                                    port = removed.port,
                                    "Service instance removed"
                                );
                            }
                        }
                    }
                }
            }
        });

        info!(service = %service_name_for_log, "Started watching service");

        Ok(())
    }

    /// 停止监听服务
    pub async fn unwatch_service(&self, service_name: &str) -> AppResult<()> {
        let mut handles = self.watch_handles.write().await;
        if let Some(handle) = handles.remove(service_name) {
            handle.cancel().await?;
            info!(service = %service_name, "Stopped watching service");
        }
        Ok(())
    }

    /// 停止所有监听
    pub async fn unwatch_all(&self) -> AppResult<()> {
        let mut handles = self.watch_handles.write().await;
        for (service_name, handle) in handles.drain() {
            if let Err(e) = handle.cancel().await {
                warn!(service = %service_name, error = %e, "Failed to cancel watch");
            }
        }
        Ok(())
    }

    /// 获取所有已发现的服务名称
    pub async fn list_services(&self) -> Vec<String> {
        let cache = self.cache.read().await;
        cache.keys().cloned().collect()
    }

    /// 获取缓存的实例数量
    pub async fn cached_instance_count(&self, service_name: &str) -> usize {
        let cache = self.cache.read().await;
        cache.get(service_name).map(|i| i.len()).unwrap_or(0)
    }

    /// 过滤实例（根据配置）
    fn filter_instances(&self, instances: Vec<ServiceInstance>) -> Vec<ServiceInstance> {
        if self.config.healthy_only {
            instances
                .into_iter()
                .filter(|i| i.status == ServiceStatus::Healthy)
                .collect()
        } else {
            instances
        }
    }

    /// 清除缓存
    pub async fn clear_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }

    /// 清除指定服务的缓存
    pub async fn clear_service_cache(&self, service_name: &str) {
        let mut cache = self.cache.write().await;
        cache.remove(service_name);
    }
}

/// 服务发现器构建器
pub struct ServiceDiscoveryBuilder {
    config: DiscoveryConfig,
    lb_strategy: LoadBalanceStrategy,
    watch_services: Vec<String>,
}

impl ServiceDiscoveryBuilder {
    /// 创建构建器
    pub fn new() -> Self {
        Self {
            config: DiscoveryConfig::default(),
            lb_strategy: LoadBalanceStrategy::default(),
            watch_services: Vec::new(),
        }
    }

    /// 设置前缀
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.config.prefix = prefix.into();
        self
    }

    /// 设置是否只返回健康实例
    pub fn with_healthy_only(mut self, healthy_only: bool) -> Self {
        self.config.healthy_only = healthy_only;
        self
    }

    /// 设置负载均衡策略
    pub fn with_load_balance(mut self, strategy: LoadBalanceStrategy) -> Self {
        self.lb_strategy = strategy;
        self
    }

    /// 添加要监听的服务
    pub fn watch(mut self, service_name: impl Into<String>) -> Self {
        self.watch_services.push(service_name.into());
        self
    }

    /// 构建服务发现器
    pub async fn build(self, client: EtcdClient) -> AppResult<ServiceDiscovery> {
        let discovery = ServiceDiscovery::new(client, self.config)
            .with_load_balance(self.lb_strategy);

        // 初始化监听
        for service in self.watch_services {
            discovery.refresh_service(&service).await?;
            discovery.watch_service(&service).await?;
        }

        Ok(discovery)
    }
}

impl Default for ServiceDiscoveryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discovery_config_default() {
        let config = DiscoveryConfig::default();
        assert_eq!(config.prefix, "/services");
        assert!(config.healthy_only);
    }

    #[test]
    fn test_load_balance_strategy_default() {
        let strategy = LoadBalanceStrategy::default();
        assert!(matches!(strategy, LoadBalanceStrategy::RoundRobin));
    }

    #[test]
    fn test_builder_chain() {
        let builder = ServiceDiscoveryBuilder::new()
            .with_prefix("/my-services")
            .with_healthy_only(false)
            .with_load_balance(LoadBalanceStrategy::Random)
            .watch("service-a")
            .watch("service-b");

        assert_eq!(builder.config.prefix, "/my-services");
        assert!(!builder.config.healthy_only);
        assert!(matches!(builder.lb_strategy, LoadBalanceStrategy::Random));
        assert_eq!(builder.watch_services.len(), 2);
    }
}
