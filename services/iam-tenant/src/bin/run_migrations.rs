//! 数据库迁移工具
//! 
//! 使用项目的配置系统自动从 Vault 获取数据库配置并运行迁移

use config::AppConfig;
use secrecy::ExposeSecret;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 加载配置（使用 iam-tenant 服务配置）
    let config = AppConfig::load("config", "iam-tenant").await?;
    
    // 获取数据库 URL
    let database_url = config.database.url.expose_secret();
    
    println!("Running migrations...");
    println!("Database: {}", mask_password(database_url));
    
    // 创建连接池
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;
    
    // 运行迁移
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;
    
    println!("✅ Migrations completed successfully!");
    
    Ok(())
}

fn mask_password(url: &str) -> String {
    url.split('@')
        .enumerate()
        .map(|(i, part)| {
            if i == 0 {
                // 隐藏密码部分
                if let Some(pos) = part.rfind(':') {
                    format!("{}:***", &part[..pos])
                } else {
                    part.to_string()
                }
            } else {
                part.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("@")
}
