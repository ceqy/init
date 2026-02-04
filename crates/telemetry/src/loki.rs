//! Loki 日志推送模块

use tracing_loki::url::Url;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer};

/// Loki 配置
#[derive(Debug, Clone)]
pub struct LokiConfig {
    /// Loki 推送地址 (例如: http://loki:3100)
    pub endpoint: String,
    /// 服务名称标签
    pub service_name: String,
    /// 环境标签 (例如: dev, staging, prod)
    pub environment: String,
}

/// 创建 Loki layer
pub fn create_loki_layer<S>(
    config: &LokiConfig,
) -> (
    impl Layer<S> + Send + Sync + 'static,
    tracing_loki::BackgroundTask,
)
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    let url = Url::parse(&config.endpoint).expect("Invalid Loki endpoint URL");

    tracing_loki::builder()
        .label("service", &config.service_name)
        .expect("Invalid service label")
        .label("environment", &config.environment)
        .expect("Invalid environment label")
        .build_url(url)
        .expect("Failed to build Loki layer")
}

/// 初始化带 Loki 的 tracing（开发环境）
///
/// 返回 BackgroundTask handle，调用方需要 spawn 到 tokio runtime
pub fn init_tracing_with_loki(log_level: &str, config: &LokiConfig) -> tokio::task::JoinHandle<()> {
    let (loki_layer, task) = create_loki_layer(config);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(log_level));

    tracing_subscriber::registry()
        .with(loki_layer)
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();

    tokio::spawn(task)
}

/// 初始化带 Loki 的 JSON tracing（生产环境）
///
/// 返回 BackgroundTask handle，调用方需要 spawn 到 tokio runtime
pub fn init_tracing_json_with_loki(
    log_level: &str,
    config: &LokiConfig,
) -> tokio::task::JoinHandle<()> {
    let (loki_layer, task) = create_loki_layer(config);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(log_level));

    tracing_subscriber::registry()
        .with(loki_layer)
        .with(filter)
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    tokio::spawn(task)
}
