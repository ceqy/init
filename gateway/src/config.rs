//! Gateway 配置

use std::env;

#[derive(Debug, Clone)]
pub struct GatewayConfig {
    pub host: String,
    pub port: u16,
    pub jwt_secret: String,
    /// IAM 服务端点（静态配置，当 etcd 不可用时使用）
    pub iam_endpoint: String,
    /// Tenant 服务端点（静态配置，当 etcd 不可用时使用）
    pub tenant_endpoint: String,
    pub redis_url: String,
    #[allow(dead_code)]
    pub cors_allowed_origins: Vec<String>,
    /// OTLP endpoint for distributed tracing (e.g., http://jaeger:4317)
    pub otlp_endpoint: Option<String>,
    /// Loki endpoint for log aggregation (e.g., http://loki:3100)
    pub loki_endpoint: Option<String>,
    /// etcd 端点列表（用于服务发现）
    pub etcd_endpoints: Vec<String>,
    /// 是否启用服务发现
    pub enable_service_discovery: bool,
}

impl GatewayConfig {
    pub fn from_env() -> Self {
        // 安全关键配置必须从环境变量读取，不提供默认值
        let jwt_secret = env::var("JWT_SECRET")
            .expect("JWT_SECRET environment variable must be set. Generate a secure random key (at least 32 bytes).");

        // 验证 JWT 密钥强度
        if jwt_secret.len() < 32 {
            panic!("JWT_SECRET must be at least 32 characters long for security.");
        }

        // Redis URL 必须显式配置
        let redis_url = env::var("REDIS_URL")
            .expect("REDIS_URL environment variable must be set (e.g., redis://localhost:6379 or redis://:password@localhost:6379).");

        // CORS 配置：从环境变量读取允许的源，用逗号分隔
        let cors_allowed_origins = env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        // OTLP endpoint (可选)
        let otlp_endpoint = env::var("OTLP_ENDPOINT").ok();

        // Loki endpoint (可选)
        let loki_endpoint = env::var("LOKI_ENDPOINT").ok();

        // etcd 端点（用于服务发现）
        let etcd_endpoints: Vec<String> = env::var("ETCD_ENDPOINTS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        // 是否启用服务发现
        let enable_service_discovery = env::var("ENABLE_SERVICE_DISCOVERY")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(!etcd_endpoints.is_empty());

        Self {
            host: env::var("GATEWAY_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("GATEWAY_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            jwt_secret,
            iam_endpoint: env::var("IAM_ENDPOINT")
                .unwrap_or_else(|_| "http://127.0.0.1:50051".to_string()),
            tenant_endpoint: env::var("TENANT_ENDPOINT")
                .unwrap_or_else(|_| "http://127.0.0.1:50053".to_string()),
            redis_url,
            cors_allowed_origins,
            otlp_endpoint,
            loki_endpoint,
            etcd_endpoints,
            enable_service_discovery,
        }
    }
}
