//! Etcd 配置

use serde::Deserialize;

/// Etcd 配置
#[derive(Debug, Clone, Deserialize)]
pub struct EtcdConfig {
    /// Etcd 端点列表 (如 ["http://10.0.0.10:2379"])
    pub endpoints: Vec<String>,
    /// 用户名 (可选)
    pub username: Option<String>,
    /// 密码 (可选)
    pub password: Option<String>,
    /// 连接超时 (秒)
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_secs: u64,
}

fn default_connect_timeout() -> u64 {
    5
}

impl EtcdConfig {
    /// 创建新配置
    pub fn new(endpoints: Vec<String>) -> Self {
        Self {
            endpoints,
            username: None,
            password: None,
            connect_timeout_secs: default_connect_timeout(),
        }
    }

    /// 从单个端点创建
    pub fn from_endpoint(endpoint: impl Into<String>) -> Self {
        Self::new(vec![endpoint.into()])
    }

    /// 设置认证
    pub fn with_auth(mut self, username: impl Into<String>, password: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self.password = Some(password.into());
        self
    }

    /// 设置连接超时
    pub fn with_connect_timeout(mut self, secs: u64) -> Self {
        self.connect_timeout_secs = secs;
        self
    }
}
