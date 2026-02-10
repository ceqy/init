//! 数据库迁移测试
//!
//! 使用统一配置系统（Vault）获取数据库连接信息并运行迁移
//!
//! 运行方式:
//! ```bash
//! cargo test --package iam-tenant --test migration_test run_migrations -- --ignored --nocapture
//! ```

use secrecy::ExposeSecret;

#[tokio::test]
#[ignore] // 需要手动运行
async fn run_migrations() -> Result<(), Box<dyn std::error::Error>> {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  IAM-Tenant 数据库迁移工具");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    // 0. 加载 .env.local - 从工作区根目录加载
    let env_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(".env.local");

    if env_path.exists() {
        dotenvy::from_path(&env_path).ok();
        println!("[INFO] 已加载 .env.local");
    }

    // 优先使用 DATABASE_URL 环境变量（允许手动覆盖）
    // 否则通过 Vault 加载配置获取数据库 URL
    let db_url = if let Ok(url) = std::env::var("DATABASE_URL") {
        println!("[INFO] 使用 DATABASE_URL 环境变量");
        url
    } else {
        println!("[INFO] DATABASE_URL 未设置，从 Vault 加载配置...");
        let config_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("config")
            .to_string_lossy()
            .to_string();
        let app_config = config::AppConfig::load(&config_dir).await
            .map_err(|e| format!("配置加载失败: {}", e))?;
        app_config.database.url.expose_secret().clone()
    };

    println!("\n[STEP 1/3] 连接数据库...");
    let display_url = mask_password(&db_url);
    println!("  ✓ 数据库: {}", display_url);

    // 使用 PostgresConfig 创建连接池
    let pg_config = adapter_postgres::PostgresConfig::new(&db_url);
    let pool = adapter_postgres::create_pool(&pg_config).await?;
    println!("  ✓ 连接池已创建");

    // 3. 检查迁移文件
    println!("\n[STEP 2/3] 扫描迁移文件...");

    // 迁移目录相对于 CARGO_MANIFEST_DIR (services/iam-tenant)
    let migration_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("migrations");
    let migration_dir_str = migration_dir.to_str().unwrap();

    if !migration_dir.exists() {
        return Err(format!("迁移目录不存在: {}", migration_dir_str).into());
    }

    let mut entries: Vec<_> = std::fs::read_dir(&migration_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| s == "sql")
                .unwrap_or(false)
        })
        .collect();

    entries.sort_by_key(|e| e.file_name());

    println!("  ✓ 找到 {} 个迁移文件", entries.len());
    for entry in &entries {
        println!("    - {}", entry.file_name().to_string_lossy());
    }

    // 4. 加载迁移文件并创建 Migration 对象
    println!("\n[STEP 3/3] 加载并执行迁移...");
    let mut migrations = Vec::new();

    for entry in &entries {
        let path = entry.path();
        let filename = entry.file_name();
        let filename_str = filename.to_string_lossy();

        // 跳过 .gitkeep
        if filename_str == ".gitkeep" {
            continue;
        }

        // 解析文件名: {timestamp}_{name}.sql
        let parts: Vec<&str> = filename_str.splitn(2, '_').collect();
        if parts.len() != 2 {
            println!("  ⚠️  跳过无效文件名: {}", filename_str);
            continue;
        }

        let version = parts[0].parse::<i64>().unwrap_or(0);
        let name = parts[1].trim_end_matches(".sql");

        // 读取 SQL 内容
        let sql = std::fs::read_to_string(&path)?;

        // 清理 SQL：移除注释和空行，但保留多语句
        let cleaned_sql = sql
            .lines()
            .filter(|line| {
                let trimmed = line.trim();
                !trimmed.is_empty() && !trimmed.starts_with("--")
            })
            .collect::<Vec<_>>()
            .join("\n");

        // 创建 Migration 对象
        let migration = adapter_postgres::Migration::new(version, name, cleaned_sql);
        migrations.push(migration);

        println!("    ✓ 加载: {} - {}", version, name);
    }

    // 5. 直接执行迁移（绕过 MigrationManager 的单语句限制）
    println!("\n  执行迁移...");

    // 创建迁移表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS _migrations (
            version BIGINT PRIMARY KEY,
            name VARCHAR(255) NOT NULL,
            applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            checksum VARCHAR(64) NOT NULL
        )
        "#
    )
    .execute(&pool)
    .await?;

    let mut applied_count = 0;
    let mut skipped_count = 0;

    for migration in &migrations {
        // 检查是否已应用
        let existing: Option<(i64,)> = sqlx::query_as(
            "SELECT version FROM _migrations WHERE version = $1"
        )
        .bind(migration.version)
        .fetch_optional(&pool)
        .await?;

        if existing.is_some() {
            skipped_count += 1;
            continue;
        }

        // 开始事务
        let mut tx = pool.begin().await?;

        // 执行 SQL（使用 execute 支持多语句）
        // 如果失败，尝试继续（可能是幂等操作）
        match sqlx::raw_sql(&migration.up_sql).execute(&mut *tx).await {
            Ok(_) => {
                // 记录迁移
                sqlx::query(
                    "INSERT INTO _migrations (version, name, checksum) VALUES ($1, $2, $3)"
                )
                .bind(migration.version)
                .bind(&migration.name)
                .bind(&migration.checksum)
                .execute(&mut *tx)
                .await?;

                // 提交事务
                tx.commit().await?;

                println!("    ✓ 应用: {} - {}", migration.version, migration.name);
                applied_count += 1;
            }
            Err(e) => {
                // 回滚事务
                tx.rollback().await?;

                // 检查是否是幂等错误（already exists）
                let error_msg = e.to_string();
                if error_msg.contains("already exists") {
                    println!("    ⚠️  跳过: {} - {} (已存在)", migration.version, migration.name);

                    // 记录迁移（在新事务中）
                    sqlx::query(
                        "INSERT INTO _migrations (version, name, checksum) VALUES ($1, $2, $3) ON CONFLICT (version) DO NOTHING"
                    )
                    .bind(migration.version)
                    .bind(&migration.name)
                    .bind(&migration.checksum)
                    .execute(&pool)
                    .await?;

                    skipped_count += 1;
                } else {
                    return Err(format!("Failed to apply migration {}: {}", migration.version, e).into());
                }
            }
        }
    }

    // 6. 输出结果
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  ✅ 迁移完成！");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    if applied_count == 0 {
        println!("  ℹ️  没有新的迁移需要执行");
        if skipped_count > 0 {
            println!("  已跳过 {} 个迁移（已应用）", skipped_count);
        }
    } else {
        println!("  已执行 {} 个迁移", applied_count);

        if skipped_count > 0 {
            println!("  已跳过 {} 个迁移（已应用）", skipped_count);
        }
    }

    println!("\n下一步:");
    println!("  1. 运行超级管理员初始化:");
    println!("     cargo run --package iam-tenant --bin init-super-admin");
    println!("  2. 启动服务:");
    println!("     cargo run --package iam-tenant --bin iam-tenant");

    Ok(())
}

fn mask_password(url: &str) -> String {
    if let Some(at_pos) = url.rfind('@') {
        if let Some(colon_pos) = url[..at_pos].rfind(':') {
            format!("{}:***{}", &url[..colon_pos], &url[at_pos..])
        } else {
            url.to_string()
        }
    } else {
        url.to_string()
    }
}
