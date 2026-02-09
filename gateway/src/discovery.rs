//! 服务发现模块
//!
//! 提供从 etcd 动态发现后端服务的功能

use adapter_etcd::{
    EtcdClient, EtcdConfig, LoadBalanceStrategy, ServiceDiscovery, ServiceDiscoveryBuilder,
};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

/// 服务发现管理器
#[derive(Clone)]
pub struct ServiceDiscoveryManager {
    discovery: Option<Arc<RwLock<ServiceDiscovery>>>,
}

impl ServiceDiscoveryManager {
    /// 创建新的服务发现管理器
    pub fn new() -> Self {
        Self { discovery: None }
    }

    /// 初始化服务发现
    pub async fn init(
        &mut self,
        etcd_endpoints: Vec<String>,
        services: Vec<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if etcd_endpoints.is_empty() {
            info!("No etcd endpoints configured, service discovery disabled");
            return Ok(());
        }

        // 创建 etcd 客户端
        let etcd_config = EtcdConfig::new(etcd_endpoints);
        let client = match EtcdClient::new(etcd_config).await {
            Ok(c) => c,
            Err(e) => {
                warn!("Failed to connect to etcd: {}, service discovery disabled", e);
                return Ok(());
            }
        };

        // 构建服务发现器
        let mut builder = ServiceDiscoveryBuilder::new()
            .with_load_balance(LoadBalanceStrategy::RoundRobin)
            .with_healthy_only(true);

        for service in &services {
            builder = builder.watch(*service);
        }

        let discovery = builder.build(client).await?;

        self.discovery = Some(Arc::new(RwLock::new(discovery)));

        info!(
            services = ?services,
            "Service discovery initialized"
        );

        Ok(())
    }

    /// 获取服务端点
    pub async fn get_endpoint(&self, service_name: &str) -> Option<String> {
        if let Some(discovery) = &self.discovery {
            let discovery = discovery.read().await;
            match discovery.get_endpoint(service_name).await {
                Ok(endpoint) => endpoint,
                Err(e) => {
                    warn!(service = %service_name, error = %e, "Failed to get service endpoint");
                    None
                }
            }
        } else {
            None
        }
    }

    /// 获取服务的所有端点
    #[allow(dead_code)]
    pub async fn get_all_endpoints(&self, service_name: &str) -> Vec<String> {
        if let Some(discovery) = &self.discovery {
            let discovery = discovery.read().await;
            match discovery.get_instances(service_name).await {
                Ok(instances) => instances.into_iter().map(|i| i.endpoint()).collect(),
                Err(e) => {
                    warn!(service = %service_name, error = %e, "Failed to get service instances");
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        }
    }

    /// 检查服务发现是否可用
    pub fn is_enabled(&self) -> bool {
        self.discovery.is_some()
    }

    /// 刷新服务
    #[allow(dead_code)]
    pub async fn refresh(&self, service_name: &str) {
        if let Some(discovery) = &self.discovery {
            let discovery = discovery.read().await;
            if let Err(e) = discovery.refresh_service(service_name).await {
                warn!(service = %service_name, error = %e, "Failed to refresh service");
            }
        }
    }
}

impl Default for ServiceDiscoveryManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 服务名称常量
pub mod services {
    pub const IAM_ACCESS: &str = "iam-access";
    pub const IAM_TENANT: &str = "iam-tenant";
    #[allow(dead_code)]
    pub const IAM_IDENTITY: &str = "iam-identity";
}
