//! config - 配置加载库

use figment::{
    Figment,
    providers::{Env, Format, Serialized, Toml},
};
use serde::Deserialize;
use std::collections::HashMap;
use thiserror::Error;

use secrecy::Secret;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Failed to load config: {0}")]
    Load(#[from] Box<figment::Error>),
    #[error("Vault error: {0}")]
    Vault(String),
}

/// 获取当前环境的 Vault 路径前缀
/// 根据 APP_ENV 返回: dev, staging, 或 prod
fn get_env_prefix() -> Option<&'static str> {
    match std::env::var("APP_ENV").as_deref() {
        Ok("production") | Ok("prod") => Some("prod"),
        Ok("staging") | Ok("stage") => Some("staging"),
        Ok("development") | Ok("dev") => Some("dev"),
        _ => None, // 本地开发通常不带前缀
    }
}

/// 构建带环境前缀的 Vault 路径
/// 例如: "infra/database/postgresql" -> "secret/data/dev/infra/database/postgresql"
fn build_env_path(base_path: &str) -> String {
    let mount_path = std::env::var("VAULT_MOUNT_PATH").unwrap_or_else(|_| "secret".to_string());
    if let Some(prefix) = get_env_prefix() {
        format!("{}/data/{}/{}", mount_path, prefix, base_path)
    } else {
        format!("{}/data/{}", mount_path, base_path)
    }
}

/// 数据库配置
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: Secret<String>,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
    /// 可选: 读库 URL（用于读写分离）
    pub read_url: Option<Secret<String>>,
    /// 可选: 读库最大连接数
    #[serde(default = "default_read_max_connections")]
    pub read_max_connections: u32,
}

fn default_max_connections() -> u32 {
    // 根据环境自动调整连接池大小
    // 开发环境: 10, 生产环境: 50
    match std::env::var("APP_ENV").as_deref() {
        Ok("production") => 50,
        _ => 10,
    }
}

fn default_read_max_connections() -> u32 {
    // 读库连接数通常可以更多，因为读操作更频繁
    match std::env::var("APP_ENV").as_deref() {
        Ok("production") => 100,
        _ => 20,
    }
}

/// Redis 配置
#[derive(Debug, Clone, Deserialize)]
pub struct RedisConfig {
    pub url: Secret<String>,
}

/// Kafka 配置
#[derive(Debug, Clone, Deserialize)]
pub struct KafkaConfig {
    pub bootstrap_servers: String,
    pub host: String,
    pub port: u16,
    pub security_protocol: Option<String>,
    pub sasl_mechanism: Option<String>,
    pub username: Option<String>,
    pub password: Option<Secret<String>>,
}

/// Etcd 配置
#[derive(Debug, Clone, Deserialize)]
pub struct EtcdConfig {
    pub url: Option<Secret<String>>,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<Secret<String>>,
}

impl EtcdConfig {
    /// 获取连接 URL，优先使用显式 url，否则从 host:port 构建
    pub fn connection_url(&self) -> String {
        if let Some(ref url) = self.url {
            use secrecy::ExposeSecret;
            url.expose_secret().clone()
        } else {
            format!("http://{}:{}", self.host, self.port)
        }
    }
}

/// ClickHouse 配置
#[derive(Debug, Clone, Deserialize)]
pub struct ClickHouseConfig {
    pub url: Secret<String>,
    pub database: String,
    pub user: Option<String>,
    pub password: Option<Secret<String>>,

    // 连接池配置
    #[serde(default = "default_ch_pool_min")]
    pub pool_min: u32,
    #[serde(default = "default_ch_pool_max")]
    pub pool_max: u32,
    #[serde(default = "default_ch_connection_timeout_secs")]
    pub connection_timeout_secs: u64,
    #[serde(default = "default_ch_idle_timeout_secs")]
    pub idle_timeout_secs: u64,

    // 重试配置
    #[serde(default = "default_ch_retry_max_attempts")]
    pub retry_max_attempts: u32,
    #[serde(default = "default_ch_retry_initial_delay_ms")]
    pub retry_initial_delay_ms: u64,
    #[serde(default = "default_ch_retry_max_delay_ms")]
    pub retry_max_delay_ms: u64,

    // 批量写入配置
    #[serde(default = "default_ch_batch_size")]
    pub batch_size: usize,
    #[serde(default = "default_ch_batch_timeout_secs")]
    pub batch_timeout_secs: u64,

    // 压缩配置
    #[serde(default = "default_ch_compression")]
    pub compression: String,

    // 集群配置（可选）
    pub cluster_name: Option<String>,
    #[serde(default)]
    pub replicas: Vec<ClickHouseReplicaConfig>,
}

/// ClickHouse 副本配置
#[derive(Debug, Clone, Deserialize)]
pub struct ClickHouseReplicaConfig {
    pub url: String,
    #[serde(default = "default_replica_weight")]
    pub weight: u32,
}

fn default_ch_pool_min() -> u32 {
    1
}

fn default_ch_pool_max() -> u32 {
    10
}

fn default_ch_connection_timeout_secs() -> u64 {
    30
}

fn default_ch_idle_timeout_secs() -> u64 {
    600
}

fn default_ch_retry_max_attempts() -> u32 {
    3
}

fn default_ch_retry_initial_delay_ms() -> u64 {
    100
}

fn default_ch_retry_max_delay_ms() -> u64 {
    10000
}

fn default_ch_batch_size() -> usize {
    10000
}

fn default_ch_batch_timeout_secs() -> u64 {
    5
}

fn default_ch_compression() -> String {
    "lz4".to_string()
}

fn default_replica_weight() -> u32 {
    1
}

/// JWT 配置
#[derive(Debug, Clone, Deserialize)]
pub struct JwtConfig {
    pub secret: Secret<String>,
    #[serde(default = "default_expires_in")]
    pub expires_in: u64,
    #[serde(default = "default_refresh_expires_in")]
    pub refresh_expires_in: u64,
}

fn default_expires_in() -> u64 {
    3600
}

fn default_refresh_expires_in() -> u64 {
    604800
}

/// 服务器配置
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

/// 遥测配置
#[derive(Debug, Clone, Deserialize)]
pub struct TelemetryConfig {
    #[serde(default = "default_log_level")]
    pub log_level: String,
    pub otlp_endpoint: Option<String>,
    pub loki_endpoint: Option<String>,
}

fn default_log_level() -> String {
    "info".to_string()
}

/// 邮件配置
#[derive(Debug, Clone, Deserialize)]
pub struct EmailConfig {
    pub smtp_host: String,
    pub smtp_port: u16,
    pub username: String,
    pub password: Secret<String>,
    pub from_email: String,
    pub from_name: String,
    #[serde(default)]
    pub use_tls: bool,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
}

fn default_timeout_secs() -> u64 {
    30
}

/// 密码重置配置
#[derive(Debug, Clone, Deserialize)]
pub struct PasswordResetConfig {
    #[serde(default = "default_token_expires_minutes")]
    pub token_expires_minutes: i64,
    #[serde(default = "default_max_requests_per_hour")]
    pub max_requests_per_hour: u32,
    pub reset_link_base_url: String,
}

fn default_token_expires_minutes() -> i64 {
    15
}

fn default_max_requests_per_hour() -> u32 {
    3
}

/// WebAuthn 配置
#[derive(Debug, Clone, Deserialize)]
pub struct WebAuthnConfig {
    pub rp_id: String,
    pub rp_origin: String,
}

/// MinIO 配置
#[derive(Debug, Clone, Deserialize)]
pub struct MinioConfig {
    pub endpoint: String,
    pub console_url: Option<String>,
    pub host: String,
    pub api_port: u16,
    pub console_port: Option<u16>,
    pub access_key: Secret<String>,
    pub secret_key: Secret<String>,
    pub region: Option<String>,
}

/// Elasticsearch 配置
#[derive(Debug, Clone, Deserialize)]
pub struct ElasticsearchConfig {
    pub url: String,
    pub username: String,
    pub password: Secret<String>,
}

/// Grafana 配置
#[derive(Debug, Clone, Deserialize)]
pub struct GrafanaConfig {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Secret<String>,
}

/// Prometheus 配置
#[derive(Debug, Clone, Deserialize)]
pub struct PrometheusConfig {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<Secret<String>>,
}

/// Alertmanager 配置
#[derive(Debug, Clone, Deserialize)]
pub struct AlertmanagerConfig {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<Secret<String>>,
}

/// Node Exporter 配置
#[derive(Debug, Clone, Deserialize)]
pub struct NodeExporterConfig {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<Secret<String>>,
}

/// Loki 配置
#[derive(Debug, Clone, Deserialize)]
pub struct LokiConfig {
    pub url: String,
    pub host: String,
    pub port: u16,
}

/// Jaeger 配置
#[derive(Debug, Clone, Deserialize)]
pub struct JaegerConfig {
    pub url: String,
    pub host: String,
    pub ui_port: u16,
    pub otlp_grpc_port: u16,
    pub otlp_http_port: u16,
}

/// Promtail 配置
#[derive(Debug, Clone, Deserialize)]
pub struct PromtailConfig {
    pub url: String,
    pub host: String,
    pub port: u16,
}

/// RabbitMQ 配置
#[derive(Debug, Clone, Deserialize)]
pub struct RabbitMQConfig {
    pub url: Secret<String>,
    pub management_url: Option<String>,
    pub host: String,
    pub amqp_port: u16,
    pub management_port: Option<u16>,
    pub username: String,
    pub password: Secret<String>,
    pub connection_string: Option<Secret<String>>,
}

/// SSH 配置
#[derive(Debug, Clone, Deserialize)]
pub struct SshConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Secret<String>,
}

/// Cockpit 配置
#[derive(Debug, Clone, Deserialize)]
pub struct CockpitConfig {
    pub url: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Secret<String>,
}

/// 消息队列聚合配置
#[derive(Debug, Clone, Deserialize)]
pub struct MqConfig {
    pub kafka: Option<KafkaConfig>,
    pub rabbitmq: Option<RabbitMQConfig>,
}

/// 监控服务聚合配置
#[derive(Debug, Clone, Deserialize)]
pub struct MonitoringConfig {
    pub grafana: Option<GrafanaConfig>,
    pub prometheus: Option<PrometheusConfig>,
    pub alertmanager: Option<AlertmanagerConfig>,
    pub node_exporter: Option<NodeExporterConfig>,
    pub loki: Option<LokiConfig>,
    pub jaeger: Option<JaegerConfig>,
    pub promtail: Option<PromtailConfig>,
}

/// 系统服务聚合配置
#[derive(Debug, Clone, Deserialize)]
pub struct SystemConfig {
    pub ssh: Option<SshConfig>,
    pub cockpit: Option<CockpitConfig>,
}

/// 应用配置
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub etcd: Option<EtcdConfig>,
    pub clickhouse: Option<ClickHouseConfig>,
    pub jwt: JwtConfig,
    pub server: ServerConfig,
    pub telemetry: TelemetryConfig,
    pub email: Option<EmailConfig>,
    pub password_reset: Option<PasswordResetConfig>,
    pub webauthn: Option<WebAuthnConfig>,
    pub minio: Option<MinioConfig>,
    pub elasticsearch: Option<ElasticsearchConfig>,
    pub mq: Option<MqConfig>,
    pub monitoring: Option<MonitoringConfig>,
    pub system: Option<SystemConfig>,
}

impl AppConfig {
    /// 从配置文件或 Vault 加载配置
    ///
    /// 配置加载策略：
    /// - 如果设置了 VAULT_ADDR + VAULT_ROLE_ID + VAULT_SECRET_ID，从 Vault 加载
    /// - 否则从本地配置文件加载（适用于本地开发）
    ///
    /// 环境变量始终具有最高优先级，可覆盖任何配置源
    pub async fn load(config_dir: &str) -> Result<Self, ConfigError> {
        // 自动加载 .env.local（如果存在）
        // 优先从 config_dir 的祖先目录查找（适配 services/xxx/config 结构）
        let config_path = std::path::Path::new(config_dir);
        let mut search_dir = if config_path.is_absolute() {
            config_path.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(config_path)
        };
        let mut loaded_env = false;
        // 从 config_dir 向上查找 .env.local
        for _ in 0..5 {
            let env_file = search_dir.join(".env.local");
            if env_file.exists() {
                dotenvy::from_path(&env_file).ok();
                loaded_env = true;
                break;
            }
            if !search_dir.pop() {
                break;
            }
        }
        // fallback: 当前工作目录
        if !loaded_env {
            dotenvy::from_filename(".env.local").ok();
        }

        // 检查是否配置了 Vault 凭证
        let vault_addr = std::env::var("VAULT_ADDR").ok();
        let role_id = std::env::var("VAULT_ROLE_ID").ok();
        let secret_id = std::env::var("VAULT_SECRET_ID").ok();

        // 如果 Vault 凭证完整，使用 Vault 模式
        if let (Some(vault_addr), Some(role_id), Some(secret_id)) =
            (vault_addr, role_id, secret_id)
        {
            return Self::load_from_vault(&vault_addr, &role_id, &secret_id).await;
        }

        // 否则使用本地配置文件模式
        eprintln!("Vault credentials not found, loading from local config files");
        Self::load_from_files(config_dir).await
    }

    /// 从本地配置文件加载（本地开发模式）
    async fn load_from_files(config_dir: &str) -> Result<Self, ConfigError> {
        let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());

        // 配置文件加载顺序：default.toml -> {env}.toml -> 环境变量
        // 环境变量优先级: APP_ 前缀 > 无前缀（向后兼容）
        let figment = Figment::new()
            .merge(Toml::file(format!("{}/default.toml", config_dir)))
            .merge(Toml::file(format!("{}/{}.toml", config_dir, app_env)))
            .merge(Env::prefixed("APP_").split("_"));

        let config: Self = figment.extract().map_err(Box::new)?;
        eprintln!(
            "Loaded config from files for environment: {}",
            config.app_env
        );
        Ok(config)
    }

    /// 从 Vault 加载配置（生产模式）
    async fn load_from_vault(
        vault_addr: &str,
        role_id: &str,
        secret_id: &str,
    ) -> Result<Self, ConfigError> {
        let env_prefix = get_env_prefix();

        // 2. 准备拉取路径 - 使用环境感知的路径
        let mut paths = HashMap::new();

        // 辅助函数：获取环境变量或使用默认的环境感知路径
        let get_path = |env_var: &str, default_base: &str| -> String {
            std::env::var(env_var).unwrap_or_else(|_| build_env_path(default_base))
        };

        // 顶级应用配置 (app_name, app_env)
        paths.insert(
            "",
            get_path("VAULT_APP_PATH", "services/common/app"),
        );

        // 核心基础设施
        paths.insert(
            "database",
            get_path("VAULT_DB_PATH", "infra/database/postgresql"),
        );
        paths.insert(
            "redis",
            get_path("VAULT_REDIS_PATH", "infra/database/redis"),
        );
        paths.insert("etcd", get_path("VAULT_ETCD_PATH", "infra/database/etcd"));
        paths.insert(
            "clickhouse",
            get_path("VAULT_CLICKHOUSE_PATH", "infra/database/clickhouse"),
        );

        // 认证与安全
        paths.insert("jwt", get_path("VAULT_JWT_PATH", "infra/auth/jwt"));

        // 邮件服务
        paths.insert("email", get_path("VAULT_EMAIL_PATH", "infra/email/smtp"));

        // 服务共享配置
        paths.insert(
            "webauthn",
            get_path("VAULT_WEBAUTHN_PATH", "services/common/webauthn"),
        );
        paths.insert(
            "password_reset",
            get_path(
                "VAULT_PASSWORD_RESET_PATH",
                "services/common/password_reset",
            ),
        );
        paths.insert(
            "telemetry",
            get_path("VAULT_TELEMETRY_PATH", "services/common/telemetry"),
        );
        paths.insert(
            "server",
            get_path("VAULT_SERVER_PATH", "services/common/server"),
        );

        // 存储与搜索
        paths.insert("minio", get_path("VAULT_MINIO_PATH", "infra/storage/minio"));
        paths.insert(
            "elasticsearch",
            get_path("VAULT_ES_PATH", "infra/database/elasticsearch"),
        );

        // 消息队列 (聚合)
        paths.insert("mq.kafka", get_path("VAULT_KAFKA_PATH", "infra/mq/kafka"));
        paths.insert(
            "mq.rabbitmq",
            get_path("VAULT_RABBITMQ_PATH", "infra/mq/rabbitmq"),
        );

        // 监控 (聚合)
        paths.insert(
            "monitoring.grafana",
            get_path("VAULT_GRAFANA_PATH", "infra/monitoring/grafana"),
        );
        paths.insert(
            "monitoring.prometheus",
            get_path("VAULT_PROMETHEUS_PATH", "infra/monitoring/prometheus"),
        );
        paths.insert(
            "monitoring.alertmanager",
            get_path("VAULT_ALERTMANAGER_PATH", "infra/monitoring/alertmanager"),
        );
        paths.insert(
            "monitoring.node_exporter",
            get_path("VAULT_NODE_EXPORTER_PATH", "infra/monitoring/node-exporter"),
        );
        paths.insert(
            "monitoring.loki",
            get_path("VAULT_LOKI_PATH", "infra/monitoring/loki"),
        );
        paths.insert(
            "monitoring.jaeger",
            get_path("VAULT_JAEGER_PATH", "infra/monitoring/jaeger"),
        );
        paths.insert(
            "monitoring.promtail",
            get_path("VAULT_PROMTAIL_PATH", "infra/monitoring/promtail"),
        );

        // 系统服务 (聚合)
        paths.insert("system.ssh", get_path("VAULT_SSH_PATH", "system/ssh"));
        paths.insert(
            "system.cockpit",
            get_path("VAULT_COCKPIT_PATH", "system/cockpit"),
        );

        eprintln!(
            "Loading Vault secrets for environment: {}",
            env_prefix.unwrap_or("local")
        );

        // 3. 从 Vault 加载配置
        let vault_secrets = fetch_vault_secrets(vault_addr, role_id, secret_id, paths).await?;

        // 4. 合并配置源：Vault secrets + 环境变量覆盖
        let figment = Figment::new()
            .merge(Serialized::globals(vault_secrets))
            .merge(Env::prefixed("APP_").split("_"));

        let config: Self = figment.extract().map_err(Box::new)?;

        Ok(config)
    }

    /// 是否为生产环境
    pub fn is_production(&self) -> bool {
        self.app_env == "production"
    }

    /// 是否为开发环境
    pub fn is_development(&self) -> bool {
        self.app_env == "development"
    }
}
/// 从 Vault 获取秘密并解析为 Figment 可用的 JSON 对象
async fn fetch_vault_secrets(
    addr: &str,
    role_id: &str,
    secret_id: &str,
    paths: HashMap<&str, String>,
) -> Result<serde_json::Value, ConfigError> {
    use adapter_vault::{VaultClient, VaultConfigBuilder};

    // 创建 Vault 客户端
    let mount_path = std::env::var("VAULT_MOUNT_PATH").unwrap_or_else(|_| "secret".to_string());
    let config = VaultConfigBuilder::new(addr)
        .with_approle(role_id.to_string(), secret_id.to_string())
        .with_mount_path(mount_path)
        .build();

    let client = VaultClient::new(config)
        .await
        .map_err(|e| ConfigError::Vault(format!("Failed to create Vault client: {}", e)))?;

    let mut root = serde_json::json!({});

    for (prefix, path) in paths {
        if path.is_empty() {
            continue;
        }

        // 从路径中提取实际的 secret 路径 (例如: secret/data/xxx -> xxx)
        let mount_path = std::env::var("VAULT_MOUNT_PATH").unwrap_or_else(|_| "secret".to_string());
        let data_prefix = format!("{}/data/", mount_path);
        let mount_prefix = format!("{}/", mount_path);

        let secret_path = path
            .strip_prefix(&data_prefix)
            .or_else(|| path.strip_prefix(&mount_prefix))
            .unwrap_or(&path)
            .to_string();

        // 读取秘密
        let secret_data = match client.get_secret(&secret_path).await {
            Ok(data) => data,
            Err(e) => {
                // 秘密不存在时跳过，不报错
                eprintln!("Warning: Failed to read secret at {}: {}", secret_path, e);
                continue;
            }
        };

        // 将数据合并到 root JSON 对象
        // 空前缀表示顶级字段
        if prefix.is_empty() {
            let root_obj = root.as_object_mut().expect("root is always a JSON object");
            for (key, val) in &secret_data {
                let final_val = if let Ok(n) = val.parse::<i64>() {
                    serde_json::json!(n)
                } else if let Ok(f) = val.parse::<f64>() {
                    serde_json::json!(f)
                } else if val == "true" {
                    serde_json::json!(true)
                } else if val == "false" {
                    serde_json::json!(false)
                } else {
                    serde_json::json!(val)
                };
                root_obj.insert(key.clone(), final_val);
            }
            continue;
        }

        let parts: Vec<&str> = prefix.split('.').collect();
        let mut current = root.as_object_mut().expect("root is always a JSON object");

        for (i, part) in parts.iter().enumerate() {
            if i == parts.len() - 1 {
                let section = current
                    .entry(part.to_string())
                    .or_insert(serde_json::json!({}))
                    .as_object_mut()
                    .ok_or_else(|| ConfigError::Vault(format!("Path conflict at {}", part)))?;

                for (key, val) in &secret_data {
                    // 智能类型转换：Vault KV 通常将所有内容存为字符串
                    let final_val = if let Ok(n) = val.parse::<i64>() {
                        serde_json::json!(n)
                    } else if let Ok(f) = val.parse::<f64>() {
                        serde_json::json!(f)
                    } else if val == "true" {
                        serde_json::json!(true)
                    } else if val == "false" {
                        serde_json::json!(false)
                    } else {
                        serde_json::json!(val)
                    };
                    section.insert(key.clone(), final_val);
                }
            } else {
                let next = current
                    .entry(part.to_string())
                    .or_insert(serde_json::json!({}))
                    .as_object_mut()
                    .ok_or_else(|| ConfigError::Vault(format!("Path conflict at {}", part)))?;
                current = next;
            }
        }
    }

    Ok(root)
}

#[cfg(test)]
mod tests;
