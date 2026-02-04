//! MinIO 配置

use serde::Deserialize;

/// MinIO 配置
#[derive(Debug, Clone, Deserialize)]
pub struct MinioConfig {
    /// MinIO 服务端点 (如 http://10.0.0.10:9000)
    pub endpoint: String,
    /// 访问密钥
    pub access_key: String,
    /// 密钥
    pub secret_key: String,
    /// 区域 (可选，默认 us-east-1)
    #[serde(default = "default_region")]
    pub region: String,
    /// 是否使用 HTTPS
    #[serde(default)]
    pub use_ssl: bool,
    /// 默认 Bucket
    pub default_bucket: Option<String>,
}

fn default_region() -> String {
    "us-east-1".to_string()
}

impl MinioConfig {
    /// 创建新配置
    pub fn new(
        endpoint: impl Into<String>,
        access_key: impl Into<String>,
        secret_key: impl Into<String>,
    ) -> Self {
        Self {
            endpoint: endpoint.into(),
            access_key: access_key.into(),
            secret_key: secret_key.into(),
            region: default_region(),
            use_ssl: false,
            default_bucket: None,
        }
    }

    /// 设置区域
    pub fn with_region(mut self, region: impl Into<String>) -> Self {
        self.region = region.into();
        self
    }

    /// 设置默认 Bucket
    pub fn with_default_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.default_bucket = Some(bucket.into());
        self
    }

    /// 启用 SSL
    pub fn with_ssl(mut self) -> Self {
        self.use_ssl = true;
        self
    }
}
