//! RabbitMQ 配置

use serde::Deserialize;

/// RabbitMQ 配置
#[derive(Debug, Clone, Deserialize)]
pub struct RabbitMQConfig {
    /// AMQP URL (如 amqp://user:pass@host:5672)
    pub url: String,
    /// 虚拟主机
    #[serde(default = "default_vhost")]
    pub vhost: String,
    /// 心跳间隔 (秒)
    #[serde(default = "default_heartbeat")]
    pub heartbeat: u16,
    /// 连接超时 (秒)
    #[serde(default = "default_connection_timeout")]
    pub connection_timeout: u64,
}

fn default_vhost() -> String {
    "/".to_string()
}

fn default_heartbeat() -> u16 {
    60
}

fn default_connection_timeout() -> u64 {
    10
}

impl RabbitMQConfig {
    /// 创建新配置
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            vhost: default_vhost(),
            heartbeat: default_heartbeat(),
            connection_timeout: default_connection_timeout(),
        }
    }

    /// 从组件创建 URL
    pub fn from_parts(host: &str, port: u16, username: &str, password: &str) -> Self {
        let url = format!("amqp://{}:{}@{}:{}", username, password, host, port);
        Self::new(url)
    }

    /// 设置虚拟主机
    pub fn with_vhost(mut self, vhost: impl Into<String>) -> Self {
        self.vhost = vhost.into();
        self
    }

    /// 设置心跳间隔
    pub fn with_heartbeat(mut self, heartbeat: u16) -> Self {
        self.heartbeat = heartbeat;
        self
    }
}
