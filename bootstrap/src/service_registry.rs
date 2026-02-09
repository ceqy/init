//! 服务注册集成模块
//!
//! 提供服务启动时自动注册到 etcd 的功能

use adapter_etcd::{
    EtcdClient, EtcdConfig, RegistryConfig, ServiceInstance, ServiceRegistry, ServiceStatus,
};
use config::AppConfig;
use std::sync::Arc;
use tracing::{info, warn};

/// 服务注册管理器
#[derive(Clone)]
pub struct ServiceRegistryManager {
    registry: Option<Arc<ServiceRegistry>>,
}

impl ServiceRegistryManager {
    /// 创建新的注册管理器
    pub fn new() -> Self {
        Self { registry: None }
    }

    /// 初始化并注册服务
    pub async fn register(
        &mut self,
        config: &AppConfig,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // 检查是否配置了 etcd
        let etcd_config = match &config.etcd {
            Some(etcd) => etcd,
            None => {
                info!("etcd not configured, skipping service registration");
                return Ok(());
            }
        };

        // 构建 etcd 配置
        let mut etcd_client_config =
            EtcdConfig::from_endpoint(etcd_config.connection_url());

        if let (Some(user), Some(pass)) = (&etcd_config.username, &etcd_config.password) {
            etcd_client_config =
                etcd_client_config.with_auth(user.clone(), pass.expose_secret().clone());
        }

        // 创建 etcd 客户端
        let client = match EtcdClient::new(etcd_client_config).await {
            Ok(c) => c,
            Err(e) => {
                warn!("Failed to connect to etcd: {}, skipping service registration", e);
                return Ok(());
            }
        };

        // 创建注册配置
        let registry_config = RegistryConfig::default()
            .with_lease_ttl(30)
            .with_heartbeat_interval(10);

        // 创建注册器
        let registry = ServiceRegistry::new(client, registry_config);

        // 获取本机地址
        let host = if config.server.host == "0.0.0.0" || config.server.host == "::" {
            // 如果绑定到所有接口，尝试获取本机 IP
            get_local_ip().unwrap_or_else(|| "127.0.0.1".to_string())
        } else {
            config.server.host.clone()
        };

        // 创建服务实例
        let instance = ServiceInstance::new(&config.app_name, host, config.server.port)
            .with_metadata("version", env!("CARGO_PKG_VERSION"))
            .with_metadata("env", &config.app_env);

        // 注册服务
        registry.register(instance).await?;

        self.registry = Some(Arc::new(registry));

        Ok(())
    }

    /// 更新服务状态
    pub async fn update_status(&self, status: ServiceStatus) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(registry) = &self.registry {
            registry.update_status(status).await?;
        }
        Ok(())
    }

    /// 注销服务
    pub async fn deregister(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(registry) = &self.registry {
            registry.deregister().await?;
        }
        Ok(())
    }

    /// 检查是否已注册
    pub fn is_registered(&self) -> bool {
        self.registry.is_some()
    }
}

impl Default for ServiceRegistryManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 获取本机 IP 地址
fn get_local_ip() -> Option<String> {
    // 尝试从环境变量获取
    if let Ok(ip) = std::env::var("SERVICE_HOST") {
        return Some(ip);
    }

    if let Ok(ip) = std::env::var("POD_IP") {
        return Some(ip);
    }

    // 尝试通过网络接口获取
    // 这里使用一个简单的方法：连接到一个外部地址来获取本机 IP
    use std::net::UdpSocket;
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let addr = socket.local_addr().ok()?;
    Some(addr.ip().to_string())
}

use secrecy::ExposeSecret;
