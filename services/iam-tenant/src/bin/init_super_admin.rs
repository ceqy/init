//! 超级管理员租户初始化脚本
//!
//! 用于创建系统超级管理员租户，该租户拥有最高权限
//!
//! ## 使用方法
//!
//! 自动从 .env.local 加载配置：
//!
//! ```bash
//! cargo run --package iam-tenant --bin init-super-admin
//! ```
//!
//! 或通过环境变量指定数据库：
//!
//! ```bash
//! DATABASE_URL="postgres://user:pass@host:port/db" cargo run --package iam-tenant --bin init-super-admin
//! ```

use std::sync::Arc;

use adapter_postgres::{PostgresConfig, create_pool};
use iam_tenant::domain::entities::tenant::{IsolationLevel, Tenant};
use iam_tenant::domain::repositories::TenantRepository;
use iam_tenant::infrastructure::persistence::PostgresTenantRepository;
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  超级管理员租户初始化工具");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    // 加载 .env.local (如果存在) - 从工作区根目录加载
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

    // 从环境变量获取数据库 URL，或使用默认值
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:PgPass16e52b03222c75c5bc539c442450bb7f@10.0.0.10:5432/init".to_string());

    println!("\n[STEP 1/3] 连接数据库...");
    let display_url = mask_password(&database_url);
    println!("  ✓ 数据库: {}", display_url);

    // 创建数据库连接池
    let pg_config = PostgresConfig::new(&database_url);
    let pool = create_pool(&pg_config).await?;

    println!("  ✓ 连接池已创建");

    // 创建 Repository
    let tenant_repo: Arc<dyn TenantRepository> =
        Arc::new(PostgresTenantRepository::new(pool.clone()));

    println!("\n[STEP 2/3] 检查超级管理员租户...");
    
    // 检查是否已存在超级管理员租户
    let super_admin_slug = "super-admin";
    if let Ok(Some(existing)) = tenant_repo.find_by_slug(super_admin_slug).await {
        println!("  ⚠️  超级管理员租户已存在，跳过创建");
        println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("  ℹ️  租户信息");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
        println!("Tenant ID:       {}", existing.id);
        println!("Slug:            {}", existing.slug);
        println!("Name:            {}", existing.name);
        println!("Email:           {}", existing.email);
        println!("Status:          {:?}", existing.status);
        println!("Isolation Level: {:?}", existing.isolation_level);
        println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
        return Ok(());
    }

    println!("  ✓ 超级管理员租户不存在，开始创建");

    println!("\n[STEP 3/3] 创建超级管理员租户...");

    // 创建超级管理员租户
    let super_admin_tenant = Tenant::new_enterprise(
        super_admin_slug.to_string(),
        "Super Admin".to_string(),
        "admin@system.local".to_string(),
        Uuid::parse_str("00000000-0000-0000-0000-000000000001")?, // 固定的区域 ID
        IsolationLevel::Shared,
        None, // 无父租户
    )?;

    println!("  ✓ 租户对象已创建");

    // 保存到数据库
    tenant_repo.save(&super_admin_tenant).await?;
    println!("  ✓ 租户已保存到数据库");

    // 激活租户
    let mut tenant = super_admin_tenant;
    tenant.activate()?;
    tenant_repo.update(&tenant).await?;
    println!("  ✓ 租户已激活");

    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  ✅ 超级管理员租户初始化完成！");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    println!("Tenant ID:       {}", tenant.id);
    println!("Slug:            {}", tenant.slug);
    println!("Name:            {}", tenant.name);
    println!("Email:           {}", tenant.email);
    println!("Status:          {:?}", tenant.status);
    println!("Isolation Level: {:?}", tenant.isolation_level);
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("\n下一步:");
    println!("  启动服务:");
    println!("    cargo run --package iam-tenant");
    println!();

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
