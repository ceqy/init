//! OTLP 分布式追踪模块
//!
//! 支持将 trace 数据导出到 Jaeger 等 OTLP 兼容的后端

use opentelemetry::{trace::TracerProvider, KeyValue};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{runtime, trace::TracerProvider as SdkTracerProvider, Resource};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// OTLP 追踪配置
#[derive(Debug, Clone)]
pub struct OtlpConfig {
    /// OTLP endpoint (例如: http://jaeger:4317)
    pub endpoint: String,
    /// 服务名称
    pub service_name: String,
}

/// 初始化带 OTLP 的 tracing（开发环境）
///
/// 返回 TracerProvider，调用方需要在关闭时调用 shutdown_tracer
pub fn init_tracing_with_otlp(log_level: &str, config: &OtlpConfig) -> SdkTracerProvider {
    let (layer, provider) = create_otlp_layer(config);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(log_level));

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .with(layer)
        .init();

    provider
}

/// 初始化带 OTLP 的 JSON tracing（生产环境）
///
/// 返回 TracerProvider，调用方需要在关闭时调用 shutdown_tracer
pub fn init_tracing_json_with_otlp(log_level: &str, config: &OtlpConfig) -> SdkTracerProvider {
    let (layer, provider) = create_otlp_layer(config);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(log_level));

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().json())
        .with(layer)
        .init();

    provider
}

/// 创建 OTLP tracing layer
fn create_otlp_layer(
    config: &OtlpConfig,
) -> (
    tracing_opentelemetry::OpenTelemetryLayer<
        tracing_subscriber::Registry,
        opentelemetry_sdk::trace::Tracer,
    >,
    SdkTracerProvider,
) {
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_tonic()
        .with_endpoint(&config.endpoint)
        .build()
        .expect("Failed to create OTLP exporter");

    let provider = SdkTracerProvider::builder()
        .with_batch_exporter(exporter, runtime::Tokio)
        .with_resource(Resource::new(vec![KeyValue::new(
            "service.name",
            config.service_name.clone(),
        )]))
        .build();

    let tracer = provider.tracer("init-tracer");
    let layer = tracing_opentelemetry::layer().with_tracer(tracer);

    (layer, provider)
}

/// 关闭 tracer provider，确保所有 span 被导出
pub fn shutdown_tracer(provider: SdkTracerProvider) {
    if let Err(e) = provider.shutdown() {
        tracing::error!("Failed to shutdown tracer provider: {:?}", e);
    }
}
