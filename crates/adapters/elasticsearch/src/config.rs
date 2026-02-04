//! Elasticsearch 配置

use serde::Deserialize;

/// Elasticsearch 配置
#[derive(Debug, Clone, Deserialize)]
pub struct ElasticsearchConfig {
    /// Elasticsearch URL (如 https://10.0.0.10:9200)
    pub url: String,
    /// 用户名
    pub username: String,
    /// 密码
    pub password: String,
    /// 是否验证 SSL 证书
    #[serde(default = "default_verify_ssl")]
    pub verify_ssl: bool,
}

fn default_verify_ssl() -> bool {
    true
}

impl ElasticsearchConfig {
    /// 创建新配置
    pub fn new(
        url: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            url: url.into(),
            username: username.into(),
            password: password.into(),
            verify_ssl: true,
        }
    }

    /// 禁用 SSL 验证
    pub fn without_ssl_verify(mut self) -> Self {
        self.verify_ssl = false;
        self
    }
}
