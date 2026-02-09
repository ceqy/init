use async_trait::async_trait;
use common::AuditInfo;
use errors::{AppError, AppResult};
use sqlx::PgPool;

use crate::domain::entities::{FeatureFlag, FeatureFlagId, TenantId};
use crate::domain::repositories::FeatureFlagRepository;

/// PostgreSQL FeatureFlag 仓储实现
pub struct PostgresFeatureFlagRepository {
    pool: PgPool,
}

impl PostgresFeatureFlagRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl FeatureFlagRepository for PostgresFeatureFlagRepository {
    async fn find_by_id(&self, id: &FeatureFlagId) -> AppResult<Option<FeatureFlag>> {
        let row = sqlx::query_as::<_, FeatureFlagRow>(
            r#"
            SELECT id, tenant_id, feature_key, enabled, config, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_feature_flags
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find FeatureFlag: {}", e)))?;

        Ok(row.map(|r| r.into()))
    }

    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Vec<FeatureFlag>> {
        let rows = sqlx::query_as::<_, FeatureFlagRow>(
            r#"
            SELECT id, tenant_id, feature_key, enabled, config, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_feature_flags
            WHERE tenant_id = $1
            ORDER BY feature_key
            "#,
        )
        .bind(tenant_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            AppError::database(format!("Failed to find feature flags by tenant: {}", e))
        })?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn find_by_tenant_and_key(
        &self,
        tenant_id: &TenantId,
        feature_key: &str,
    ) -> AppResult<Option<FeatureFlag>> {
        let row = sqlx::query_as::<_, FeatureFlagRow>(
            r#"
            SELECT id, tenant_id, feature_key, enabled, config, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_feature_flags
            WHERE tenant_id = $1 AND feature_key = $2
            "#,
        )
        .bind(tenant_id.0)
        .bind(feature_key)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            AppError::database(format!(
                "Failed to find feature flag by tenant and key: {}",
                e
            ))
        })?;

        Ok(row.map(|r| r.into()))
    }

    async fn save(&self, feature_flag: &FeatureFlag) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO tenant_feature_flags (id, tenant_id, feature_key, enabled, config,
                                      created_at, created_by, updated_at, updated_by)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(feature_flag.id.0)
        .bind(feature_flag.tenant_id.0)
        .bind(&feature_flag.feature_key)
        .bind(feature_flag.enabled)
        .bind(&feature_flag.config)
        .bind(feature_flag.audit_info.created_at)
        .bind(feature_flag.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(feature_flag.audit_info.updated_at)
        .bind(feature_flag.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to save FeatureFlag: {}", e)))?;

        Ok(())
    }

    async fn update(&self, feature_flag: &FeatureFlag) -> AppResult<()> {
        sqlx::query(
            r#"
            UPDATE tenant_feature_flags
            SET tenant_id = $2, feature_key = $3, enabled = $4, config = $5,
                updated_at = $6, updated_by = $7
            WHERE id = $1
            "#,
        )
        .bind(feature_flag.id.0)
        .bind(feature_flag.tenant_id.0)
        .bind(&feature_flag.feature_key)
        .bind(feature_flag.enabled)
        .bind(&feature_flag.config)
        .bind(feature_flag.audit_info.updated_at)
        .bind(feature_flag.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to update FeatureFlag: {}", e)))?;

        Ok(())
    }

    async fn delete(&self, id: &FeatureFlagId) -> AppResult<()> {
        sqlx::query("DELETE FROM tenant_feature_flags WHERE id = $1")
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to delete FeatureFlag: {}", e)))?;

        Ok(())
    }

    async fn exists(&self, id: &FeatureFlagId) -> AppResult<bool> {
        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenant_feature_flags WHERE id = $1)")
                .bind(id.0)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::database(format!("Failed to check existence: {}", e)))?;

        Ok(result.0)
    }

    async fn save_batch(&self, feature_flags: &[FeatureFlag]) -> AppResult<()> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::database(format!("Failed to begin transaction: {}", e)))?;

        for flag in feature_flags {
            sqlx::query(
                r#"
                INSERT INTO tenant_feature_flags (id, tenant_id, feature_key, enabled, config,
                                          created_at, created_by, updated_at, updated_by)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                "#,
            )
            .bind(flag.id.0)
            .bind(flag.tenant_id.0)
            .bind(&flag.feature_key)
            .bind(flag.enabled)
            .bind(&flag.config)
            .bind(flag.audit_info.created_at)
            .bind(flag.audit_info.created_by.as_ref().map(|id| id.0))
            .bind(flag.audit_info.updated_at)
            .bind(flag.audit_info.updated_by.as_ref().map(|id| id.0))
            .execute(&mut *tx)
            .await
            .map_err(|e| {
                AppError::database(format!("Failed to save feature flag in batch: {}", e))
            })?;
        }

        tx.commit()
            .await
            .map_err(|e| AppError::database(format!("Failed to commit transaction: {}", e)))?;

        Ok(())
    }

    async fn find_enabled(&self, tenant_id: &TenantId) -> AppResult<Vec<FeatureFlag>> {
        let rows = sqlx::query_as::<_, FeatureFlagRow>(
            r#"
            SELECT id, tenant_id, feature_key, enabled, config, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_feature_flags
            WHERE tenant_id = $1 AND enabled = true
            ORDER BY feature_key
            "#,
        )
        .bind(tenant_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find enabled feature flags: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        enabled: Option<bool>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<FeatureFlag>, i64)> {
        let offset = (page - 1) * page_size;

        let mut query = String::from(
            r#"
            SELECT id, tenant_id, feature_key, enabled, config, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_feature_flags
            WHERE 1=1
            "#,
        );

        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if enabled.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND enabled = ${}", bind_count));
        }

        query.push_str(&format!(
            " ORDER BY feature_key LIMIT ${} OFFSET ${}",
            bind_count + 1,
            bind_count + 2
        ));

        let mut q = sqlx::query_as::<_, FeatureFlagRow>(&query);

        if let Some(ref tid) = tenant_id {
            q = q.bind(tid.0);
        }
        if let Some(e) = enabled {
            q = q.bind(e);
        }

        let rows = q
            .bind(page_size)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to list FeatureFlags: {}", e)))?;

        let flags: Vec<FeatureFlag> = rows.into_iter().map(|r| r.into()).collect();

        // 获取总数
        let mut count_query = String::from("SELECT COUNT(*) FROM tenant_feature_flags WHERE 1=1");
        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if enabled.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND enabled = ${}", bind_count));
        }

        let mut cq = sqlx::query_as::<_, (i64,)>(&count_query);
        if let Some(ref tid) = tenant_id {
            cq = cq.bind(tid.0);
        }
        if let Some(e) = enabled {
            cq = cq.bind(e);
        }

        let total: (i64,) = cq
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to count FeatureFlags: {}", e)))?;

        Ok((flags, total.0))
    }
}

// 数据库行映射
#[derive(sqlx::FromRow)]
struct FeatureFlagRow {
    id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    feature_key: String,
    enabled: bool,
    config: sqlx::types::JsonValue,
    created_at: chrono::DateTime<chrono::Utc>,
    created_by: Option<uuid::Uuid>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<uuid::Uuid>,
}

impl From<FeatureFlagRow> for FeatureFlag {
    fn from(row: FeatureFlagRow) -> Self {
        Self {
            id: FeatureFlagId::from_uuid(row.id),
            tenant_id: TenantId::from_uuid(row.tenant_id),
            feature_key: row.feature_key,
            enabled: row.enabled,
            config: row.config,
            audit_info: AuditInfo {
                created_at: row.created_at,
                created_by: row.created_by.map(common::UserId),
                updated_at: row.updated_at,
                updated_by: row.updated_by.map(common::UserId),
            },
        }
    }
}
