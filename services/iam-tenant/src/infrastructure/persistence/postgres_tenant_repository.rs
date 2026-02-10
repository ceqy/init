use async_trait::async_trait;
use common::AuditInfo;
use errors::{AppError, AppResult};
use sqlx::PgPool;
use std::str::FromStr;
use uuid::Uuid;

use crate::domain::entities::{
    IsolationLevel, PasswordPolicy, SessionPolicy, Tenant, TenantId, TenantStatus,
};
use crate::domain::repositories::TenantRepository;
use crate::domain::value_objects::{Email, Slug, TenantDomain};

/// PostgreSQL Tenant 仓储实现
pub struct PostgresTenantRepository {
    pool: PgPool,
}

impl PostgresTenantRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TenantRepository for PostgresTenantRepository {
    async fn find_by_id(&self, id: &TenantId) -> AppResult<Option<Tenant>> {
        let row = sqlx::query_as::<_, TenantRow>(
            r#"
            SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find Tenant: {}", e)))?;

        Ok(row.and_then(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow");
                None
            }
        }))
    }

    async fn find_by_slug(&self, slug: &str) -> AppResult<Option<Tenant>> {
        let row = sqlx::query_as::<_, TenantRow>(
            r#"
            SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants
            WHERE slug = $1
            "#,
        )
        .bind(slug)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find Tenant by slug: {}", e)))?;

        Ok(row.and_then(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow");
                None
            }
        }))
    }

    async fn find_by_domain(&self, domain: &str) -> AppResult<Option<Tenant>> {
        let row = sqlx::query_as::<_, TenantRow>(
            r#"
            SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants
            WHERE domain = $1
            "#,
        )
        .bind(domain)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find Tenant by domain: {}", e)))?;

        Ok(row.and_then(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow");
                None
            }
        }))
    }

    async fn save(&self, tenant: &Tenant) -> AppResult<()> {
        let password_policy_json = serde_json::to_value(&tenant.password_policy)
            .map_err(|e| AppError::internal(format!("Failed to serialize password policy: {}", e)))?;
        let session_policy_json = serde_json::to_value(&tenant.session_policy)
            .map_err(|e| AppError::internal(format!("Failed to serialize session policy: {}", e)))?;

        sqlx::query(
            r#"
            INSERT INTO tenants (
                id, slug, domain, name, description, email, phone,
                parent_tenant_id, hierarchy_level, region_id, isolation_level,
                status, trial_start_date, trial_end_date, encryption_key_id,
                ip_whitelist, password_policy, session_policy, metadata,
                created_at, created_by, updated_at, updated_by
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23)
            "#,
        )
        .bind(tenant.id.0)
        .bind(tenant.slug.as_ref())
        .bind(tenant.domain.as_ref().map(|d| d.as_ref()))
        .bind(&tenant.name)
        .bind(&tenant.description)
        .bind(tenant.email.as_ref())
        .bind(&tenant.phone)
        .bind(tenant.parent_tenant_id.as_ref().map(|id| id.0))
        .bind(tenant.hierarchy_level as i32)
        .bind(tenant.region_id)
        .bind(tenant.isolation_level.to_string())
        .bind(tenant.status.to_string())
        .bind(tenant.trial_start_date)
        .bind(tenant.trial_end_date)
        .bind(&tenant.encryption_key_id)
        .bind(&tenant.ip_whitelist)
        .bind(password_policy_json)
        .bind(session_policy_json)
        .bind(&tenant.metadata)
        .bind(tenant.audit_info.created_at)
        .bind(tenant.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(tenant.audit_info.updated_at)
        .bind(tenant.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to save Tenant: {}", e)))?;

        Ok(())
    }

    async fn update(&self, tenant: &Tenant) -> AppResult<()> {
        let password_policy_json = serde_json::to_value(&tenant.password_policy)
            .map_err(|e| AppError::internal(format!("Failed to serialize password policy: {}", e)))?;
        let session_policy_json = serde_json::to_value(&tenant.session_policy)
            .map_err(|e| AppError::internal(format!("Failed to serialize session policy: {}", e)))?;

        sqlx::query(
            r#"
            UPDATE tenants
            SET slug = $2, domain = $3, name = $4, description = $5, email = $6, phone = $7,
                parent_tenant_id = $8, hierarchy_level = $9, region_id = $10, isolation_level = $11,
                status = $12, trial_start_date = $13, trial_end_date = $14, encryption_key_id = $15,
                ip_whitelist = $16, password_policy = $17, session_policy = $18, metadata = $19,
                updated_at = $20, updated_by = $21
            WHERE id = $1
            "#,
        )
        .bind(tenant.id.0)
        .bind(tenant.slug.as_ref())
        .bind(tenant.domain.as_ref().map(|d| d.as_ref()))
        .bind(&tenant.name)
        .bind(&tenant.description)
        .bind(tenant.email.as_ref())
        .bind(&tenant.phone)
        .bind(tenant.parent_tenant_id.as_ref().map(|id| id.0))
        .bind(tenant.hierarchy_level as i32)
        .bind(tenant.region_id)
        .bind(tenant.isolation_level.to_string())
        .bind(tenant.status.to_string())
        .bind(tenant.trial_start_date)
        .bind(tenant.trial_end_date)
        .bind(&tenant.encryption_key_id)
        .bind(&tenant.ip_whitelist)
        .bind(password_policy_json)
        .bind(session_policy_json)
        .bind(&tenant.metadata)
        .bind(tenant.audit_info.updated_at)
        .bind(tenant.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to update Tenant: {}", e)))?;

        Ok(())
    }

    async fn delete(&self, id: &TenantId) -> AppResult<()> {
        sqlx::query("DELETE FROM tenants WHERE id = $1")
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to delete Tenant: {}", e)))?;

        Ok(())
    }

    async fn exists(&self, id: &TenantId) -> AppResult<bool> {
        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE id = $1)")
                .bind(id.0)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::database(format!("Failed to check existence: {}", e)))?;

        Ok(result.0)
    }

    async fn slug_exists(&self, slug: &str) -> AppResult<bool> {
        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE slug = $1)")
                .bind(slug)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::database(format!("Failed to check slug existence: {}", e)))?;

        Ok(result.0)
    }

    async fn domain_exists(&self, domain: &str) -> AppResult<bool> {
        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenants WHERE domain = $1)")
                .bind(domain)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::database(format!("Failed to check domain existence: {}", e)))?;

        Ok(result.0)
    }

    async fn find_by_status(
        &self,
        status: TenantStatus,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<Tenant>> {
        let rows = sqlx::query_as::<_, TenantRow>(
            r#"
            SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants
            WHERE status = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(status.to_string())
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find tenants by status: {}", e)))?;

        Ok(rows.into_iter().filter_map(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow, skipping");
                None
            }
        }).collect())
    }

    async fn find_by_region(
        &self,
        region_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<Tenant>> {
        let rows = sqlx::query_as::<_, TenantRow>(
            r#"
            SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants
            WHERE region_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(region_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find tenants by region: {}", e)))?;

        Ok(rows.into_iter().filter_map(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow, skipping");
                None
            }
        }).collect())
    }

    async fn find_children(&self, parent_id: &TenantId) -> AppResult<Vec<Tenant>> {
        let rows = sqlx::query_as::<_, TenantRow>(
            r#"
            SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants
            WHERE parent_tenant_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(parent_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find child tenants: {}", e)))?;

        Ok(rows.into_iter().filter_map(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow, skipping");
                None
            }
        }).collect())
    }

    async fn list(&self, limit: i64, offset: i64) -> AppResult<Vec<Tenant>> {
        let rows = sqlx::query_as::<_, TenantRow>(
            r#"
            SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to list Tenants: {}", e)))?;

        Ok(rows.into_iter().filter_map(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow, skipping");
                None
            }
        }).collect())
    }

    async fn count(&self) -> AppResult<i64> {
        let result: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tenants")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to count Tenants: {}", e)))?;

        Ok(result.0)
    }

    async fn count_by_status(&self, status: TenantStatus) -> AppResult<i64> {
        let result: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tenants WHERE status = $1")
            .bind(status.to_string())
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to count tenants by status: {}", e)))?;

        Ok(result.0)
    }

    async fn find_by_ids(&self, ids: &[TenantId]) -> AppResult<Vec<Tenant>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let uuids: Vec<Uuid> = ids.iter().map(|id| id.0).collect();
        let rows = sqlx::query_as::<_, TenantRow>(
            r#"
            SELECT id, slug, domain, name, description, email, phone,
                   parent_tenant_id, hierarchy_level, region_id, isolation_level,
                   status, trial_start_date, trial_end_date, encryption_key_id,
                   ip_whitelist, password_policy, session_policy, metadata,
                   created_at, created_by, updated_at, updated_by
            FROM tenants
            WHERE id = ANY($1)
            "#,
        )
        .bind(&uuids)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find tenants by ids: {}", e)))?;

        Ok(rows.into_iter().filter_map(|r| match r.try_into() {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to convert TenantRow, skipping");
                None
            }
        }).collect())
    }
}

// 数据库行映射
#[derive(sqlx::FromRow)]
struct TenantRow {
    id: Uuid,
    slug: String,
    domain: Option<String>,
    name: String,
    description: Option<String>,
    email: String,
    phone: Option<String>,
    parent_tenant_id: Option<Uuid>,
    hierarchy_level: i32,
    region_id: Uuid,
    isolation_level: String,
    status: String,
    trial_start_date: Option<chrono::DateTime<chrono::Utc>>,
    trial_end_date: Option<chrono::DateTime<chrono::Utc>>,
    encryption_key_id: Option<String>,
    ip_whitelist: Vec<String>,
    password_policy: serde_json::Value,
    session_policy: serde_json::Value,
    metadata: serde_json::Value,
    created_at: chrono::DateTime<chrono::Utc>,
    created_by: Option<Uuid>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<Uuid>,
}

impl TryFrom<TenantRow> for Tenant {
    type Error = String;

    fn try_from(row: TenantRow) -> Result<Self, Self::Error> {
        let status = TenantStatus::from_str(&row.status)
            .map_err(|e| format!("Invalid status: {}", e))?;
        let isolation_level = IsolationLevel::from_str(&row.isolation_level)
            .map_err(|e| format!("Invalid isolation level: {}", e))?;
        let password_policy: PasswordPolicy = serde_json::from_value(row.password_policy)
            .map_err(|e| format!("Invalid password policy: {}", e))?;
        let session_policy: SessionPolicy = serde_json::from_value(row.session_policy)
            .map_err(|e| format!("Invalid session policy: {}", e))?;

        Ok(Self {
            id: TenantId::from_uuid(row.id),
            slug: Slug::new_unchecked(row.slug),
            domain: row.domain.map(TenantDomain::new_unchecked),
            name: row.name,
            description: row.description,
            email: Email::new_unchecked(row.email),
            phone: row.phone,
            parent_tenant_id: row.parent_tenant_id.map(TenantId::from_uuid),
            hierarchy_level: row.hierarchy_level as u8,
            region_id: row.region_id,
            isolation_level,
            status,
            trial_start_date: row.trial_start_date,
            trial_end_date: row.trial_end_date,
            encryption_key_id: row.encryption_key_id,
            ip_whitelist: row.ip_whitelist,
            password_policy,
            session_policy,
            metadata: row.metadata,
            audit_info: AuditInfo {
                created_at: row.created_at,
                created_by: row.created_by.map(common::UserId),
                updated_at: row.updated_at,
                updated_by: row.updated_by.map(common::UserId),
            },
        })
    }
}
