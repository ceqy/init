//! Alertmanager 配置

use serde::Deserialize;

/// Alertmanager 配置
#[derive(Debug, Clone, Deserialize)]
pub struct AlertmanagerConfig {
    /// Alertmanager 服务端点（完整 URL）
    #[serde(default)]
    pub endpoint: String,
    /// 服务 URL（备选字段，与 config 服务兼容）
    #[serde(default)]
    pub url: Option<String>,
    /// 主机地址（与 config 服务兼容）
    #[serde(default)]
    pub host: Option<String>,
    /// 端口（与 config 服务兼容）
    #[serde(default)]
    pub port: Option<u16>,
    /// 请求超时时间（秒）
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    /// 基础认证用户名（可选）
    #[serde(default)]
    pub username: Option<String>,
    /// 基础认证密码（可选）
    #[serde(default)]
    pub password: Option<String>,
}

fn default_timeout() -> u64 {
    30
}

impl AlertmanagerConfig {
    /// 创建新配置
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            url: None,
            host: None,
            port: None,
            timeout_secs: default_timeout(),
            username: None,
            password: None,
        }
    }

    /// 从主机和端口创建配置
    pub fn from_host_port(host: impl Into<String>, port: u16) -> Self {
        let host = host.into();
        let endpoint = format!("http://{}:{}", host, port);
        Self {
            endpoint,
            url: None,
            host: Some(host),
            port: Some(port),
            timeout_secs: default_timeout(),
            username: None,
            password: None,
        }
    }

    /// 获取有效的端点 URL
    ///
    /// 优先级：endpoint > url > host:port
    pub fn effective_endpoint(&self) -> String {
        if !self.endpoint.is_empty() {
            return self.endpoint.clone();
        }
        if let Some(url) = &self.url {
            if !url.is_empty() {
                return url.clone();
            }
        }
        if let (Some(host), Some(port)) = (&self.host, self.port) {
            return format!("http://{}:{}", host, port);
        }
        self.endpoint.clone()
    }

    /// 设置超时时间
    pub fn with_timeout(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = timeout_secs;
        self
    }

    /// 设置基础认证
    pub fn with_basic_auth(
        mut self,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        self.username = Some(username.into());
        self.password = Some(password.into());
        self
    }
}
