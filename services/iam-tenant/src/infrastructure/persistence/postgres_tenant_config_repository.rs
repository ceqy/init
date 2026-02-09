use async_trait::async_trait;
use common::AuditInfo;
use errors::{AppError, AppResult};
use sqlx::PgPool;

use crate::domain::entities::{TenantConfig, TenantConfigId, TenantId};
use crate::domain::repositories::TenantConfigRepository;

/// PostgreSQL TenantConfig 仓储实现
pub struct PostgresTenantConfigRepository {
    pool: PgPool,
}

impl PostgresTenantConfigRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TenantConfigRepository for PostgresTenantConfigRepository {
    async fn find_by_id(&self, id: &TenantConfigId) -> AppResult<Option<TenantConfig>> {
        let row = sqlx::query_as::<_, TenantConfigRow>(
            r#"
            SELECT id, tenant_id, config_type, config_value, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_configs
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find TenantConfig: {}", e)))?;

        Ok(row.map(|r| r.into()))
    }

    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Vec<TenantConfig>> {
        let rows = sqlx::query_as::<_, TenantConfigRow>(
            r#"
            SELECT id, tenant_id, config_type, config_value, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_configs
            WHERE tenant_id = $1
            ORDER BY config_type
            "#,
        )
        .bind(tenant_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find configs by tenant: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn find_by_tenant_and_key(
        &self,
        tenant_id: &TenantId,
        config_type: &str,
    ) -> AppResult<Option<TenantConfig>> {
        let row = sqlx::query_as::<_, TenantConfigRow>(
            r#"
            SELECT id, tenant_id, config_type, config_value, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_configs
            WHERE tenant_id = $1 AND config_type = $2
            "#,
        )
        .bind(tenant_id.0)
        .bind(config_type)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            AppError::database(format!("Failed to find config by tenant and key: {}", e))
        })?;

        Ok(row.map(|r| r.into()))
    }

    async fn save(&self, config: &TenantConfig) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO tenant_configs (id, tenant_id, config_type, config_value, 
                                       created_at, created_by, updated_at, updated_by)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(config.id.0)
        .bind(config.tenant_id.0)
        .bind(&config.config_type)
        .bind(&config.config_data)
        .bind(config.audit_info.created_at)
        .bind(config.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(config.audit_info.updated_at)
        .bind(config.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to save TenantConfig: {}", e)))?;

        Ok(())
    }

    async fn update(&self, config: &TenantConfig) -> AppResult<()> {
        sqlx::query(
            r#"
            UPDATE tenant_configs
            SET tenant_id = $2, config_type = $3, config_value = $4, 
                updated_at = $5, updated_by = $6
            WHERE id = $1
            "#,
        )
        .bind(config.id.0)
        .bind(config.tenant_id.0)
        .bind(&config.config_type)
        .bind(&config.config_data)
        .bind(config.audit_info.updated_at)
        .bind(config.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to update TenantConfig: {}", e)))?;

        Ok(())
    }

    async fn delete(&self, id: &TenantConfigId) -> AppResult<()> {
        sqlx::query("DELETE FROM tenant_configs WHERE id = $1")
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to delete TenantConfig: {}", e)))?;

        Ok(())
    }

    async fn exists(&self, id: &TenantConfigId) -> AppResult<bool> {
        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenant_configs WHERE id = $1)")
                .bind(id.0)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::database(format!("Failed to check existence: {}", e)))?;

        Ok(result.0)
    }

    async fn save_batch(&self, configs: &[TenantConfig]) -> AppResult<()> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::database(format!("Failed to begin transaction: {}", e)))?;

        for config in configs {
            sqlx::query(
                r#"
                INSERT INTO tenant_configs (id, tenant_id, config_type, config_value, 
                                           created_at, created_by, updated_at, updated_by)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                "#,
            )
            .bind(config.id.0)
            .bind(config.tenant_id.0)
            .bind(&config.config_type)
            .bind(&config.config_data)
            .bind(config.audit_info.created_at)
            .bind(config.audit_info.created_by.as_ref().map(|id| id.0))
            .bind(config.audit_info.updated_at)
            .bind(config.audit_info.updated_by.as_ref().map(|id| id.0))
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::database(format!("Failed to save config in batch: {}", e)))?;
        }

        tx.commit()
            .await
            .map_err(|e| AppError::database(format!("Failed to commit transaction: {}", e)))?;

        Ok(())
    }

    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        config_type: Option<String>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<TenantConfig>, i64)> {
        let offset = (page - 1) * page_size;

        let mut query = String::from(
            r#"
            SELECT id, tenant_id, config_type, config_value, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_configs
            WHERE 1=1
            "#,
        );

        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if config_type.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND config_type = ${}", bind_count));
        }

        query.push_str(&format!(
            " ORDER BY config_type LIMIT ${} OFFSET ${}",
            bind_count + 1,
            bind_count + 2
        ));

        let mut q = sqlx::query_as::<_, TenantConfigRow>(&query);

        if let Some(ref tid) = tenant_id {
            q = q.bind(tid.0);
        }
        if let Some(ck) = &config_type {
            q = q.bind(ck);
        }

        let rows = q
            .bind(page_size)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to list TenantConfigs: {}", e)))?;

        let configs: Vec<TenantConfig> = rows.into_iter().map(|r| r.into()).collect();

        // 获取总数
        let mut count_query = String::from("SELECT COUNT(*) FROM tenant_configs WHERE 1=1");
        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if config_type.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND config_type = ${}", bind_count));
        }

        let mut cq = sqlx::query_as::<_, (i64,)>(&count_query);
        if let Some(ref tid) = tenant_id {
            cq = cq.bind(tid.0);
        }
        if let Some(ck) = &config_type {
            cq = cq.bind(ck);
        }

        let total: (i64,) = cq
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to count TenantConfigs: {}", e)))?;

        Ok((configs, total.0))
    }
}

// 数据库行映射
#[derive(sqlx::FromRow)]
struct TenantConfigRow {
    id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    config_type: String,
    config_value: sqlx::types::JsonValue,
    created_at: chrono::DateTime<chrono::Utc>,
    created_by: Option<uuid::Uuid>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<uuid::Uuid>,
}

impl From<TenantConfigRow> for TenantConfig {
    fn from(row: TenantConfigRow) -> Self {
        use crate::domain::entities::ConfigType;
        use std::str::FromStr;
        
        let config_type = ConfigType::from_str(&row.config_type)
            .unwrap_or(ConfigType::Features); // 默认值

        Self {
            id: TenantConfigId::from_uuid(row.id),
            tenant_id: TenantId::from_uuid(row.tenant_id),
            config_type,
            config_data: row.config_value,
            audit_info: AuditInfo {
                created_at: row.created_at,
                created_by: row.created_by.map(common::UserId),
                updated_at: row.updated_at,
                updated_by: row.updated_by.map(common::UserId),
            },
        }
    }
}
