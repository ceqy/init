//! 基础设施连接性测试
//!
//! 验证 Vault 配置是否正确、各组件能否正常连接。
//!
//! 运行方式:
//! ```bash
//! # 运行全部连接性测试
//! cargo test --package iam-tenant --test connectivity_test -- --ignored --nocapture
//!
//! # 只测试 Vault 连接
//! cargo test --package iam-tenant --test connectivity_test test_vault -- --ignored --nocapture
//! ```

use secrecy::ExposeSecret;

/// 从 workspace 根目录加载 .env.local
fn load_env() {
    let env_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(".env.local");

    if env_path.exists() {
        dotenvy::from_path(&env_path).ok();
        println!("[INFO] 已加载 {}", env_path.display());
    } else {
        panic!("未找到 .env.local: {}", env_path.display());
    }
}

/// 获取 config 目录的绝对路径
fn config_dir() -> String {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("config")
        .to_string_lossy()
        .to_string()
}

// ─────────────────────────────────────────────
// 1. Vault 连接性
// ─────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn test_vault_connectivity() -> Result<(), Box<dyn std::error::Error>> {
    load_env();

    let vault_addr = std::env::var("VAULT_ADDR")?;
    let role_id = std::env::var("VAULT_ROLE_ID")?;
    let secret_id = std::env::var("VAULT_SECRET_ID")?;
    let mount_path = std::env::var("VAULT_MOUNT_PATH").unwrap_or_else(|_| "secret".to_string());

    println!("[STEP 1] 连接 Vault: {}", vault_addr);

    let config = adapter_vault::VaultConfigBuilder::new(&vault_addr)
        .with_approle(&role_id, &secret_id)
        .with_mount_path(&mount_path)
        .build();

    let client = adapter_vault::VaultClient::new(config).await?;
    println!("  OK  AppRole 认证成功");

    let healthy = client.health_check().await?;
    assert!(healthy, "Vault health check 返回 false");
    println!("  OK  Health check 通过");

    // 尝试读取一个已知路径
    let db_path = std::env::var("VAULT_DB_PATH")
        .unwrap_or_else(|_| "secret/data/infra/database/postgresql".to_string());
    // 去掉 secret/data/ 或 secret/ 前缀
    let secret_path = db_path
        .strip_prefix("secret/data/")
        .or_else(|| db_path.strip_prefix("secret/"))
        .unwrap_or(&db_path);

    match client.get_secret(secret_path).await {
        Ok(data) => {
            println!("  OK  读取 secret 成功: {} 个字段", data.len());
            for key in data.keys() {
                println!("       - {}", key);
            }
        }
        Err(e) => {
            println!("  WARN 读取 secret 失败: {} (路径: {})", e, secret_path);
        }
    }

    println!("\n Vault 连接性测试通过");
    Ok(())
}

// ─────────────────────────────────────────────
// 2. AppConfig 从 Vault 加载
// ─────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn test_config_load_from_vault() -> Result<(), Box<dyn std::error::Error>> {
    load_env();

    println!("[STEP 1] 通过 AppConfig::load() 从 Vault 加载配置...");
    let config = config::AppConfig::load(&config_dir(), "iam-tenant").await?;

    println!("  OK  配置加载成功");
    println!("       app_name: {}", config.app_name);
    println!("       app_env:  {}", config.app_env);

    // 验证关键字段非空
    let db_url = config.database.url.expose_secret();
    assert!(!db_url.is_empty(), "database.url 为空");
    println!("  OK  database.url 已配置 ({}...)", &mask_url(db_url));

    let redis_url = config.redis.url.expose_secret();
    assert!(!redis_url.is_empty(), "redis.url 为空");
    println!("  OK  redis.url 已配置 ({}...)", &mask_url(redis_url));

    assert!(!config.jwt.secret.expose_secret().is_empty(), "jwt.secret 为空");
    println!("  OK  jwt.secret 已配置");

    println!("  OK  server: {}:{}", config.server.host, config.server.port);

    if let Some(ref etcd) = config.etcd {
        println!("  OK  etcd: {}", etcd.connection_url());
    } else {
        println!("  WARN etcd 配置为空");
    }

    if let Some(ref mq) = config.mq {
        if let Some(ref kafka) = mq.kafka {
            println!("  OK  kafka: {}", kafka.bootstrap_servers);
        } else {
            println!("  WARN kafka 配置为空");
        }
    } else {
        println!("  WARN mq 配置为空");
    }

    println!("\n AppConfig 加载测试通过");
    Ok(())
}

// ─────────────────────────────────────────────
// 3. PostgreSQL 连接性
// ─────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn test_postgres_via_vault_config() -> Result<(), Box<dyn std::error::Error>> {
    load_env();

    println!("[STEP 1] 从 Vault 加载数据库配置...");
    let config = config::AppConfig::load(&config_dir(), "iam-tenant").await?;
    let db_url = config.database.url.expose_secret();
    println!("  OK  database.url: {}", mask_url(db_url));

    println!("[STEP 2] 创建连接池...");
    let pg_config = adapter_postgres::PostgresConfig::new(db_url);
    let pool = adapter_postgres::create_pool(&pg_config).await?;
    println!("  OK  连接池已创建");

    println!("[STEP 3] 执行 SELECT 1...");
    adapter_postgres::check_connection(&pool).await?;
    println!("  OK  查询成功");

    // 额外验证：检查 iam-tenant 的表是否存在
    let table_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = 'public' AND table_name = 'tenants'"
    )
    .fetch_one(&pool)
    .await?;

    if table_count.0 > 0 {
        println!("  OK  tenants 表存在");
    } else {
        println!("  WARN tenants 表不存在（可能需要先运行迁移）");
    }

    println!("\n PostgreSQL 连接性测试通过");
    Ok(())
}

// ─────────────────────────────────────────────
// 4. Redis 连接性
// ─────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn test_redis_via_vault_config() -> Result<(), Box<dyn std::error::Error>> {
    load_env();

    println!("[STEP 1] 从 Vault 加载 Redis 配置...");
    let config = config::AppConfig::load(&config_dir(), "iam-tenant").await?;
    let redis_url = config.redis.url.expose_secret();
    println!("  OK  redis.url: {}", mask_url(redis_url));

    println!("[STEP 2] 创建连接...");
    let mut conn = adapter_redis::create_connection_manager(redis_url).await?;
    println!("  OK  ConnectionManager 已创建");

    println!("[STEP 3] 执行 PING...");
    adapter_redis::check_connection(&mut conn).await?;
    println!("  OK  PING 成功");

    println!("\n Redis 连接性测试通过");
    Ok(())
}

// ─────────────────────────────────────────────
// 5. Etcd 连接性
// ─────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn test_etcd_via_vault_config() -> Result<(), Box<dyn std::error::Error>> {
    load_env();

    println!("[STEP 1] 从 Vault 加载 Etcd 配置...");
    let app_config = config::AppConfig::load(&config_dir(), "iam-tenant").await?;

    let etcd_config = app_config.etcd.as_ref().expect("etcd 配置为空，请检查 Vault");
    let url = etcd_config.connection_url();
    println!("  OK  etcd.url: {}", url);

    println!("[STEP 2] 创建 Etcd 客户端...");
    let mut etcd_adapter_config = adapter_etcd::EtcdConfig::from_endpoint(&url);
    if let Some(ref username) = etcd_config.username {
        if let Some(ref password) = etcd_config.password {
            etcd_adapter_config = etcd_adapter_config
                .with_auth(username, password.expose_secret());
        }
    }

    let mut client = adapter_etcd::EtcdClient::new(etcd_adapter_config).await?;
    println!("  OK  客户端已创建");

    println!("[STEP 3] 执行 GET 测试...");
    let _result = client.get("__connectivity_test__").await?;
    println!("  OK  GET 操作成功");

    println!("\n Etcd 连接性测试通过");
    Ok(())
}

// ─────────────────────────────────────────────
// 工具函数
// ─────────────────────────────────────────────

fn mask_url(url: &str) -> String {
    if let Some(at_pos) = url.rfind('@') {
        if let Some(colon_pos) = url[..at_pos].rfind(':') {
            return format!("{}:***{}", &url[..colon_pos], &url[at_pos..]);
        }
    }
    url.to_string()
}

// ─────────────────────────────────────────────
// 6. PostgreSQL 直连（绕过 Vault，使用 .env.local 中的 DATABASE_URL）
// ─────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn test_postgres_direct() -> Result<(), Box<dyn std::error::Error>> {
    load_env();

    let db_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL 未设置，请检查 .env.local");
    println!("[STEP 1] DATABASE_URL: {}", mask_url(&db_url));

    println!("[STEP 2] 创建连接池...");
    let pg_config = adapter_postgres::PostgresConfig::new(&db_url);
    let pool = adapter_postgres::create_pool(&pg_config).await?;
    println!("  OK  连接池已创建");

    println!("[STEP 3] 执行 SELECT 1...");
    adapter_postgres::check_connection(&pool).await?;
    println!("  OK  查询成功");

    let table_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = 'public' AND table_name = 'tenants'"
    )
    .fetch_one(&pool)
    .await?;

    if table_count.0 > 0 {
        println!("  OK  tenants 表存在");
    } else {
        println!("  WARN tenants 表不存在（可能需要先运行迁移）");
    }

    println!("\n PostgreSQL 直连测试通过");
    Ok(())
}

// ─────────────────────────────────────────────
// 7. Redis 直连（绕过 Vault，使用 .env.local 中的 REDIS_URL）
// ─────────────────────────────────────────────

#[tokio::test]
#[ignore]
async fn test_redis_direct() -> Result<(), Box<dyn std::error::Error>> {
    load_env();

    let redis_url = std::env::var("REDIS_URL")
        .expect("REDIS_URL 未设置，请检查 .env.local");
    println!("[STEP 1] REDIS_URL: {}", mask_url(&redis_url));

    println!("[STEP 2] 创建连接...");
    let mut conn = adapter_redis::create_connection_manager(&redis_url).await?;
    println!("  OK  ConnectionManager 已创建");

    println!("[STEP 3] 执行 PING...");
    adapter_redis::check_connection(&mut conn).await?;
    println!("  OK  PING 成功");

    println!("\n Redis 直连测试通过");
    Ok(())
}
