//! 服务运行时

use config::AppConfig;
use telemetry::{
    init_tracing, init_tracing_json, init_tracing_json_with_otlp, init_tracing_with_otlp,
    shutdown_tracer, OtlpConfig, SdkTracerProvider,
};
use tracing::info;

/// 服务运行时配置
pub struct RuntimeConfig {
    pub config_dir: String,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            config_dir: "config".to_string(),
        }
    }
}

/// 初始化服务运行时
///
/// 返回 Option<SdkTracerProvider>，调用方需要在关闭时调用 shutdown_runtime
pub fn init_runtime(config: &AppConfig) -> Option<SdkTracerProvider> {
    let provider = if let Some(otlp_endpoint) = &config.telemetry.otlp_endpoint {
        // 启用 OTLP 追踪
        let otlp_config = OtlpConfig {
            endpoint: otlp_endpoint.clone(),
            service_name: config.app_name.clone(),
        };

        let provider = if config.is_production() {
            init_tracing_json_with_otlp(&config.telemetry.log_level, &otlp_config)
        } else {
            init_tracing_with_otlp(&config.telemetry.log_level, &otlp_config)
        };

        Some(provider)
    } else {
        // 不启用 OTLP，使用原有逻辑
        if config.is_production() {
            init_tracing_json(&config.telemetry.log_level);
        } else {
            init_tracing(&config.telemetry.log_level);
        }
        None
    };

    info!(
        app_name = %config.app_name,
        app_env = %config.app_env,
        otlp_enabled = provider.is_some(),
        "Runtime initialized"
    );

    provider
}

/// 关闭运行时，确保 trace 数据被导出
pub fn shutdown_runtime(provider: Option<SdkTracerProvider>) {
    if let Some(p) = provider {
        shutdown_tracer(p);
    }
    info!("Runtime shutdown complete");
}

/// 等待关闭信号
pub async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Shutdown signal received");
}
