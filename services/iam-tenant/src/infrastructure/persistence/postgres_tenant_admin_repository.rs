#![allow(dead_code)]
use async_trait::async_trait;
use common::{AuditInfo, UserId};
use errors::{AppError, AppResult};
use sqlx::PgPool;

use crate::domain::entities::{TenantAdmin, TenantAdminId, TenantId};
use crate::domain::repositories::TenantAdminRepository;

/// PostgreSQL TenantAdmin 仓储实现
pub struct PostgresTenantAdminRepository {
    pool: PgPool,
}

impl PostgresTenantAdminRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TenantAdminRepository for PostgresTenantAdminRepository {
    async fn find_by_id(&self, id: &TenantAdminId) -> AppResult<Option<TenantAdmin>> {
        let row = sqlx::query_as::<_, TenantAdminRow>(
            r#"
            SELECT id, tenant_id, user_id, role, invited_by, invited_at, is_active, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_admins
            WHERE id = $1
            "#,
        )
        .bind(id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find TenantAdmin: {}", e)))?;

        Ok(row.map(|r| r.into()))
    }

    async fn find_by_tenant_id(&self, tenant_id: &TenantId) -> AppResult<Vec<TenantAdmin>> {
        let rows = sqlx::query_as::<_, TenantAdminRow>(
            r#"
            SELECT id, tenant_id, user_id, role, invited_by, invited_at, is_active, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_admins
            WHERE tenant_id = $1
            ORDER BY created_at
            "#,
        )
        .bind(tenant_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find admins by tenant: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn find_by_user_id(&self, user_id: &UserId) -> AppResult<Vec<TenantAdmin>> {
        let rows = sqlx::query_as::<_, TenantAdminRow>(
            r#"
            SELECT id, tenant_id, user_id, role, invited_by, invited_at, is_active, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_admins
            WHERE user_id = $1
            ORDER BY created_at
            "#,
        )
        .bind(user_id.0)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to find admins by user: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn find_by_tenant_and_user(
        &self,
        tenant_id: &TenantId,
        user_id: &UserId,
    ) -> AppResult<Option<TenantAdmin>> {
        let row = sqlx::query_as::<_, TenantAdminRow>(
            r#"
            SELECT id, tenant_id, user_id, role, invited_by, invited_at, is_active, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_admins
            WHERE tenant_id = $1 AND user_id = $2
            "#,
        )
        .bind(tenant_id.0)
        .bind(user_id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            AppError::database(format!("Failed to find admin by tenant and user: {}", e))
        })?;

        Ok(row.map(|r| r.into()))
    }

    async fn save(&self, admin: &TenantAdmin) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO tenant_admins (id, tenant_id, user_id, role, 
                                      created_at, created_by, updated_at, updated_by)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(admin.id.0)
        .bind(admin.tenant_id.0)
        .bind(admin.user_id)
        .bind(&admin.role)
        .bind(admin.audit_info.created_at)
        .bind(admin.audit_info.created_by.as_ref().map(|id| id.0))
        .bind(admin.audit_info.updated_at)
        .bind(admin.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to save TenantAdmin: {}", e)))?;

        Ok(())
    }

    async fn update(&self, admin: &TenantAdmin) -> AppResult<()> {
        sqlx::query(
            r#"
            UPDATE tenant_admins
            SET tenant_id = $2, user_id = $3, role = $4, 
                updated_at = $5, updated_by = $6
            WHERE id = $1
            "#,
        )
        .bind(admin.id.0)
        .bind(admin.tenant_id.0)
        .bind(admin.user_id)
        .bind(&admin.role)
        .bind(admin.audit_info.updated_at)
        .bind(admin.audit_info.updated_by.as_ref().map(|id| id.0))
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to update TenantAdmin: {}", e)))?;

        Ok(())
    }

    async fn delete(&self, id: &TenantAdminId) -> AppResult<()> {
        sqlx::query("DELETE FROM tenant_admins WHERE id = $1")
            .bind(id.0)
            .execute(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to delete TenantAdmin: {}", e)))?;

        Ok(())
    }

    async fn exists(&self, id: &TenantAdminId) -> AppResult<bool> {
        let result: (bool,) =
            sqlx::query_as("SELECT EXISTS(SELECT 1 FROM tenant_admins WHERE id = $1)")
                .bind(id.0)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| AppError::database(format!("Failed to check existence: {}", e)))?;

        Ok(result.0)
    }

    async fn is_admin(&self, tenant_id: &TenantId, user_id: &UserId) -> AppResult<bool> {
        let result: (bool,) = sqlx::query_as(
            "SELECT EXISTS(SELECT 1 FROM tenant_admins WHERE tenant_id = $1 AND user_id = $2)",
        )
        .bind(tenant_id.0)
        .bind(user_id.0)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::database(format!("Failed to check admin status: {}", e)))?;

        Ok(result.0)
    }

    async fn list(
        &self,
        tenant_id: Option<TenantId>,
        user_id: Option<UserId>,
        page: i32,
        page_size: i32,
    ) -> AppResult<(Vec<TenantAdmin>, i64)> {
        let offset = (page - 1) * page_size;

        let mut query = String::from(
            r#"
            SELECT id, tenant_id, user_id, role, invited_by, invited_at, is_active, 
                   created_at, created_by, updated_at, updated_by
            FROM tenant_admins
            WHERE 1=1
            "#,
        );

        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if user_id.is_some() {
            bind_count += 1;
            query.push_str(&format!(" AND user_id = ${}", bind_count));
        }

        query.push_str(&format!(
            " ORDER BY created_at DESC LIMIT ${} OFFSET ${}",
            bind_count + 1,
            bind_count + 2
        ));

        let mut q = sqlx::query_as::<_, TenantAdminRow>(&query);

        if let Some(ref tid) = tenant_id {
            q = q.bind(tid.0);
        }
        if let Some(ref uid) = user_id {
            q = q.bind(uid.0);
        }

        let rows = q
            .bind(page_size)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to list TenantAdmins: {}", e)))?;

        let admins: Vec<TenantAdmin> = rows.into_iter().map(|r| r.into()).collect();

        // 获取总数
        let mut count_query = String::from("SELECT COUNT(*) FROM tenant_admins WHERE 1=1");
        let mut bind_count = 0;
        if tenant_id.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND tenant_id = ${}", bind_count));
        }
        if user_id.is_some() {
            bind_count += 1;
            count_query.push_str(&format!(" AND user_id = ${}", bind_count));
        }

        let mut cq = sqlx::query_as::<_, (i64,)>(&count_query);
        if let Some(ref tid) = tenant_id {
            cq = cq.bind(tid.0);
        }
        if let Some(ref uid) = user_id {
            cq = cq.bind(uid.0);
        }

        let total: (i64,) = cq
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::database(format!("Failed to count TenantAdmins: {}", e)))?;

        Ok((admins, total.0))
    }
}

// 数据库行映射
#[derive(sqlx::FromRow)]
struct TenantAdminRow {
    id: uuid::Uuid,
    tenant_id: uuid::Uuid,
    user_id: uuid::Uuid,
    role: String,
    invited_by: Option<uuid::Uuid>,
    invited_at: chrono::DateTime<chrono::Utc>,
    is_active: bool,
    created_at: chrono::DateTime<chrono::Utc>,
    created_by: Option<uuid::Uuid>,
    updated_at: chrono::DateTime<chrono::Utc>,
    updated_by: Option<uuid::Uuid>,
}

impl From<TenantAdminRow> for TenantAdmin {
    fn from(row: TenantAdminRow) -> Self {
        use std::str::FromStr;
        use crate::domain::entities::AdminRole;
        
        let role = AdminRole::from_str(&row.role).unwrap_or(AdminRole::Admin);
        
        Self {
            id: TenantAdminId::from_uuid(row.id),
            tenant_id: TenantId::from_uuid(row.tenant_id),
            user_id: row.user_id,
            role,
            invited_by: row.invited_by,
            invited_at: row.invited_at,
            is_active: row.is_active,
            audit_info: AuditInfo {
                created_at: row.created_at,
                created_by: row.created_by.map(common::UserId),
                updated_at: row.updated_at,
                updated_by: row.updated_by.map(common::UserId),
            },
        }
    }
}
