use async_trait::async_trait;
use common::AuditInfo;
use errors::{AppError, AppResult};
use sqlx::PgPool;

use crate::domain::entities::{TenantId, TenantQuota, TenantQuotaId};
use crate::domain::repositories::TenantQuotaRepository;

/// PostgreSQL TenantQuota 仓储实现
pub struct PostgresTenantQuotaRepository {
    pool: PgPool,
}

impl PostgresTenantQuotaRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TenantQuotaRepository for PostgresTenantQuotaRepository {
    async fn find_by_id(&self, id: &TenantQuotaId) -> AppResult<Option<TenantQuota>> {
        let row = sqlx::query_as::<_, TenantQuotaRow>(
            r#"
            SELECT id, tenant_id, quota_key, limit_value, current_usage, reset_period, last_reset_at,
                   created_at, created_by, updated_at, updated_by
            FROM tenant_quotas
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find TenantQuota: {}", e)))?;

        Ok(row.map(|r| r.into()))
    }

    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Vec<TenantQuota>> {
        let rows = sqlx::query_as::<_, TenantQuotaRow>(
            r#"
            SELECT id, tenant_id, quota_key, limit_value, current_usage, reset_period, last_reset_at,
                   created_at, created_by, updated_at, updated_by
            FROM tenant_quotas
            WHERE tenant_id = $1
            ORDER BY quota_key
            "#,
        )
        .bind(tenant_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find quotas by tenant: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn find_by_tenant_and_resource(
        &self,
        tenant_id: &TenantId,
        quota_key: &str,
    ) -> AppResult<Option<TenantQuota>> {
        let row = sqlx::query_as::<_, TenantQuotaRow>(
            r#"
            SELECT id, tenant_id, quota_key, limit_value, current_usage, reset_period, last_reset_at,
                   created_at, created_by, updated_at, updated_by
            FROM tenant_quotas
            WHERE tenant_id = $1 AND quota_key = $2
            "#,
        )
        .bind(tenant_id.0)
        .bind(quota_key)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            AppError::database(format!("Failed to find quota by tenant and resource: {}", e))
        })?;

        Ok(row.map(|r| r.into()))
    }

    async fn save(&self, quota: &TenantQuota) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO tenant_quotas (id, tenant_id, quota_key, limit_value, current_usage,
                                      created_at, created_by, updated_at, updated_by)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(quota.id.0)
        .bind(quota.tenant_id.0)
        .bind(&quota.quota_key)
        .bind(quota.limit_value)
        .bind(quota.current_usage)
        .bind(quota.audit_info.created_at)
        .bind(quota.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(quota.audit_info.updated_at)
        .bind(quota.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to save TenantQuota: {}", e)))?;

        Ok(())
    }

    async fn update(&self, quota: &TenantQuota) -> AppResult<()> {
        sqlx::query(
            r#"
            UPDATE tenant_quotas
            SET tenant_id = $2, quota_key = $3, limit_value = $4,
                current_usage = $5, updated_at = $6, updated_by = $7
            WHERE id = $1
            "#,
        )
        .bind(quota.id.0)
        .bind(quota.tenant_id.0)
        .bind(&quota.quota_key)
        .bind(quota.limit_value)
        .bind(quota.current_usage)
        .bind(quota.audit_info.updated_at)
        .bind(quota.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to update TenantQuota: {}", e)))?;

        Ok(())
    }

    async fn delete(&self, id: &TenantQuotaId) -> AppResult<()> {
        sqlx::query("DELETE FROM tenant_quotas WHERE id = $1")
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to delete TenantQuota: {}", e)))?;

        Ok(())
    }

    async fn exists(&self, id: &TenantQuotaId) -> AppResult<bool> {
        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenant_quotas WHERE id = $1)")
                .bind(id.0)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::database(format!("Failed to check existence: {}", e)))?;

        Ok(result.0)
    }

    async fn save_batch(&self, quotas: &[TenantQuota]) -> AppResult<()> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::database(format!("Failed to begin transaction: {}", e)))?;

        for quota in quotas {
            sqlx::query(
                r#"
                INSERT INTO tenant_quotas (id, tenant_id, quota_key, limit_value, current_usage,
                                          created_at, created_by, updated_at, updated_by)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                "#,
            )
            .bind(quota.id.0)
            .bind(quota.tenant_id.0)
            .bind(&quota.quota_key)
            .bind(quota.limit_value)
            .bind(quota.current_usage)
            .bind(quota.audit_info.created_at)
            .bind(quota.audit_info.created_by.as_ref().map(|id| id.0))
            .bind(quota.audit_info.updated_at)
            .bind(quota.audit_info.updated_by.as_ref().map(|id| id.0))
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::database(format!("Failed to save quota in batch: {}", e)))?;
        }

        tx.commit()
            .await
            .map_err(|e| AppError::database(format!("Failed to commit transaction: {}", e)))?;

        Ok(())
    }

    async fn atomic_increment(
        &self,
        tenant_id: &TenantId,
        quota_key: &str,
        amount: i64,
    ) -> AppResult<TenantQuota> {
        let row = sqlx::query_as::<_, TenantQuotaRow>(
            r#"
            UPDATE tenant_quotas
            SET current_usage = current_usage + $3,
                updated_at = NOW()
            WHERE tenant_id = $1 AND quota_key = $2
            RETURNING id, tenant_id, quota_key, limit_value, current_usage, reset_period, last_reset_at,
                      created_at, created_by, updated_at, updated_by
            "#,
        )
        .bind(tenant_id.0)
        .bind(quota_key)
        .bind(amount)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to atomic increment quota: {}", e)))?
        .ok_or_else(|| AppError::not_found("Quota not found for this resource type"))?;

        Ok(row.into())
    }

    async fn find_exceeded(&self, tenant_id: &TenantId) -> AppResult<Vec<TenantQuota>> {
        let rows = sqlx::query_as::<_, TenantQuotaRow>(
            r#"
            SELECT id, tenant_id, quota_key, limit_value, current_usage, reset_period, last_reset_at,
                   created_at, created_by, updated_at, updated_by
            FROM tenant_quotas
            WHERE tenant_id = $1 AND current_usage >= limit_value
            ORDER BY quota_key
            "#,
        )
        .bind(tenant_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find exceeded quotas: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        quota_key: Option<String>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<TenantQuota>, i64)> {
        let offset = (page - 1) * page_size;

        let mut query = String::from(
            r#"
            SELECT id, tenant_id, quota_key, limit_value, current_usage, reset_period, last_reset_at,
                   created_at, created_by, updated_at, updated_by
            FROM tenant_quotas
            WHERE 1=1
            "#,
        );

        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if quota_key.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND quota_key = ${}", bind_count));
        }

        query.push_str(&format!(
            " ORDER BY created_at DESC LIMIT ${} OFFSET ${}",
            bind_count + 1,
            bind_count + 2
        ));

        let mut q = sqlx::query_as::<_, TenantQuotaRow>(&query);

        if let Some(ref tid) = tenant_id {
            q = q.bind(tid.0);
        }
        if let Some(rt) = &quota_key {
            q = q.bind(rt);
        }

        let rows = q
            .bind(page_size)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to list TenantQuotas: {}", e)))?;

        let quotas: Vec<TenantQuota> = rows.into_iter().map(|r| r.into()).collect();

        // 获取总数
        let mut count_query = String::from("SELECT COUNT(*) FROM tenant_quotas WHERE 1=1");
        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if quota_key.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND quota_key = ${}", bind_count));
        }

        let mut cq = sqlx::query_as::<_, (i64,)>(&count_query);
        if let Some(ref tid) = tenant_id {
            cq = cq.bind(tid.0);
        }
        if let Some(rt) = &quota_key {
            cq = cq.bind(rt);
        }

        let total: (i64,) = cq
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to count TenantQuotas: {}", e)))?;

        Ok((quotas, total.0))
    }
}

// 数据库行映射
#[derive(sqlx::FromRow)]
struct TenantQuotaRow {
    id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    quota_key: String,
    limit_value: i64,
    current_usage: i64,
    reset_period: Option<String>,
    last_reset_at: Option<chrono::DateTime<chrono::Utc>>,
    created_at: chrono::DateTime<chrono::Utc>,
    created_by: Option<uuid::Uuid>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<uuid::Uuid>,
}

impl From<TenantQuotaRow> for TenantQuota {
    fn from(row: TenantQuotaRow) -> Self {
        use crate::domain::entities::ResetPeriod;

        let reset_period = row.reset_period.and_then(|s| match s.as_str() {
            "Daily" | "DAILY" => Some(ResetPeriod::Daily),
            "Weekly" | "WEEKLY" => Some(ResetPeriod::Weekly),
            "Monthly" | "MONTHLY" => Some(ResetPeriod::Monthly),
            _ => None,
        });

        Self {
            id: TenantQuotaId::from_uuid(row.id),
            tenant_id: TenantId::from_uuid(row.tenant_id),
            quota_key: row.quota_key,
            limit_value: row.limit_value,
            current_usage: row.current_usage,
            reset_period,
            last_reset_at: row.last_reset_at,
            audit_info: AuditInfo {
                created_at: row.created_at,
                created_by: row.created_by.map(common::UserId),
                updated_at: row.updated_at,
                updated_by: row.updated_by.map(common::UserId),
            },
        }
    }
}
