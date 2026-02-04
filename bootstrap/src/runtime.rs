//! 服务运行时

use config::AppConfig;
use telemetry::{
    LokiConfig, OtlpConfig, SdkTracerProvider, init_tracing, init_tracing_json,
    init_tracing_json_with_loki, init_tracing_json_with_otlp, init_tracing_with_loki,
    init_tracing_with_otlp, shutdown_tracer,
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

/// 运行时资源，包含需要在关闭时清理的资源
pub struct RuntimeResources {
    pub tracer_provider: Option<SdkTracerProvider>,
    pub loki_task: Option<tokio::task::JoinHandle<()>>,
}

/// 初始化服务运行时
///
/// 返回 RuntimeResources，调用方需要在关闭时调用 shutdown_runtime
// 初始化服务运行时
///
/// 返回 RuntimeResources，调用方需要在关闭时调用 shutdown_runtime
pub fn init_runtime(config: &AppConfig) -> RuntimeResources {
    // 优先从 monitoring (Vault) 中获取配置
    let (otlp_endpoint, loki_endpoint) = if let Some(monitoring) = &config.monitoring {
        let otlp = monitoring
            .jaeger
            .as_ref()
            .map(|j| format!("http://{}:{}", j.host, j.otlp_grpc_port));
        let loki = monitoring
            .loki
            .as_ref()
            .map(|l| format!("http://{}:{}", l.host, l.port));
        (otlp, loki)
    } else {
        (None, None)
    };

    // 如果 monitoring 中没有，回退到 telemetry 配置
    let otlp_endpoint = otlp_endpoint.or_else(|| config.telemetry.otlp_endpoint.clone());
    let loki_endpoint = loki_endpoint.or_else(|| config.telemetry.loki_endpoint.clone());

    let otlp_enabled = otlp_endpoint.is_some();
    let loki_enabled = loki_endpoint.is_some();

    let (tracer_provider, loki_task) = match (otlp_enabled, loki_enabled) {
        // 只启用 OTLP
        (true, false) => {
            let otlp_config = OtlpConfig {
                endpoint: otlp_endpoint.unwrap(),
                service_name: config.app_name.clone(),
            };

            let provider = if config.is_production() {
                init_tracing_json_with_otlp(&config.telemetry.log_level, &otlp_config)
            } else {
                init_tracing_with_otlp(&config.telemetry.log_level, &otlp_config)
            };

            (Some(provider), None)
        }
        // 只启用 Loki
        (false, true) => {
            let loki_config = LokiConfig {
                endpoint: loki_endpoint.unwrap(),
                service_name: config.app_name.clone(),
                environment: config.app_env.clone(),
            };

            let task = if config.is_production() {
                init_tracing_json_with_loki(&config.telemetry.log_level, &loki_config)
            } else {
                init_tracing_with_loki(&config.telemetry.log_level, &loki_config)
            };

            (None, Some(task))
        }
        // 都不启用
        (false, false) => {
            if config.is_production() {
                init_tracing_json(&config.telemetry.log_level);
            } else {
                init_tracing(&config.telemetry.log_level);
            }
            (None, None)
        }
        // 同时启用 OTLP 和 Loki - 优先使用 OTLP
        (true, true) => {
            let otlp_config = OtlpConfig {
                endpoint: otlp_endpoint.unwrap(),
                service_name: config.app_name.clone(),
            };

            let provider = if config.is_production() {
                init_tracing_json_with_otlp(&config.telemetry.log_level, &otlp_config)
            } else {
                init_tracing_with_otlp(&config.telemetry.log_level, &otlp_config)
            };

            // TODO: 支持同时启用 OTLP 和 Loki 需要重构 layer 组合逻辑
            tracing::warn!(
                "Both OTLP and Loki are enabled, using OTLP only. Loki support with OTLP requires additional implementation."
            );

            (Some(provider), None)
        }
    };

    info!(
        app_name = %config.app_name,
        app_env = %config.app_env,
        otlp_enabled = tracer_provider.is_some(),
        loki_enabled = loki_task.is_some(),
        "Runtime initialized"
    );

    RuntimeResources {
        tracer_provider,
        loki_task,
    }
}

/// 关闭运行时，确保 trace 数据被导出
pub fn shutdown_runtime(resources: RuntimeResources) {
    if let Some(p) = resources.tracer_provider {
        shutdown_tracer(p);
    }
    if let Some(task) = resources.loki_task {
        task.abort();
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
