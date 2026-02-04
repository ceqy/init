//! PostgreSQL 密码重置令牌仓储实现

use async_trait::async_trait;
use common::{TenantId, UserId};
use errors::{AppError, AppResult};
use sqlx::PgPool;
use tracing::{debug, warn};

use crate::domain::auth::{PasswordResetToken, PasswordResetTokenId};
use crate::domain::repositories::auth::PasswordResetRepository;

/// PostgreSQL 密码重置令牌仓储
pub struct PostgresPasswordResetRepository {
    pool: PgPool,
}

/// 数据库行模型
#[derive(sqlx::FromRow)]
pub struct PasswordResetTokenRow {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub token_hash: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub used: bool,
    pub used_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl PasswordResetTokenRow {
    pub fn into_token(self, tenant_id: TenantId) -> PasswordResetToken {
        PasswordResetToken {
            id: PasswordResetTokenId::from_uuid(self.id),
            user_id: UserId::from_uuid(self.user_id),
            tenant_id,
            token_hash: self.token_hash,
            expires_at: self.expires_at,
            used: self.used,
            used_at: self.used_at,
            created_at: self.created_at,
        }
    }
}

impl PostgresPasswordResetRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PasswordResetRepository for PostgresPasswordResetRepository {
    async fn save(&self, token: &PasswordResetToken) -> AppResult<()> {
        debug!(token_id = %token.id, user_id = %token.user_id, "Saving password reset token");

        sqlx::query(
            r#"
            INSERT INTO password_reset_tokens (
                id, user_id, token_hash, expires_at, used, used_at, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(token.id.0)
        .bind(token.user_id.0)
        .bind(&token.token_hash)
        .bind(token.expires_at)
        .bind(token.used)
        .bind(token.used_at)
        .bind(token.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to save password reset token");
            AppError::database(format!("Failed to save password reset token: {}", e))
        })?;

        debug!(token_id = %token.id, "Password reset token saved successfully");
        Ok(())
    }

    async fn find_by_id(
        &self,
        id: &PasswordResetTokenId,
        tenant_id: &TenantId,
    ) -> AppResult<Option<PasswordResetToken>> {
        debug!(token_id = %id, tenant_id = %tenant_id, "Finding password reset token by ID");

        let row = sqlx::query_as::<_, PasswordResetTokenRow>(
            r#"
            SELECT prt.id, prt.user_id, prt.token_hash, prt.expires_at, 
                   prt.used, prt.used_at, prt.created_at
            FROM password_reset_tokens prt
            INNER JOIN users u ON prt.user_id = u.id
            WHERE prt.id = $1 AND u.tenant_id = $2
            "#,
        )
        .bind(id.0)
        .bind(tenant_id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to find password reset token");
            AppError::database(format!("Failed to find password reset token: {}", e))
        })?;

        Ok(row.map(|r| PasswordResetToken {
            id: PasswordResetTokenId::from_uuid(r.id),
            user_id: UserId::from_uuid(r.user_id),
            tenant_id: tenant_id.clone(),
            token_hash: r.token_hash,
            expires_at: r.expires_at,
            used: r.used,
            used_at: r.used_at,
            created_at: r.created_at,
        }))
    }

    async fn find_by_token_hash(
        &self,
        token_hash: &str,
        tenant_id: &TenantId,
    ) -> AppResult<Option<PasswordResetToken>> {
        debug!(tenant_id = %tenant_id, "Finding password reset token by hash");

        let row = sqlx::query_as::<_, PasswordResetTokenRow>(
            r#"
            SELECT prt.id, prt.user_id, prt.token_hash, prt.expires_at, 
                   prt.used, prt.used_at, prt.created_at
            FROM password_reset_tokens prt
            INNER JOIN users u ON prt.user_id = u.id
            WHERE prt.token_hash = $1 AND u.tenant_id = $2
            ORDER BY prt.created_at DESC
            LIMIT 1
            "#,
        )
        .bind(token_hash)
        .bind(tenant_id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to find password reset token by hash");
            AppError::database(format!("Failed to find password reset token: {}", e))
        })?;

        Ok(row.map(|r| PasswordResetToken {
            id: PasswordResetTokenId::from_uuid(r.id),
            user_id: UserId::from_uuid(r.user_id),
            tenant_id: tenant_id.clone(),
            token_hash: r.token_hash,
            expires_at: r.expires_at,
            used: r.used,
            used_at: r.used_at,
            created_at: r.created_at,
        }))
    }

    async fn update(&self, token: &PasswordResetToken) -> AppResult<()> {
        debug!(token_id = %token.id, "Updating password reset token");

        let result = sqlx::query(
            r#"
            UPDATE password_reset_tokens
            SET used = $1, used_at = $2
            WHERE id = $3
            "#,
        )
        .bind(token.used)
        .bind(token.used_at)
        .bind(token.id.0)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to update password reset token");
            AppError::database(format!("Failed to update password reset token: {}", e))
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("Password reset token not found"));
        }

        debug!(token_id = %token.id, "Password reset token updated successfully");
        Ok(())
    }

    async fn mark_as_used(&self, id: &PasswordResetTokenId, tenant_id: &TenantId) -> AppResult<()> {
        debug!(token_id = %id, tenant_id = %tenant_id, "Marking password reset token as used");

        let result = sqlx::query(
            r#"
            UPDATE password_reset_tokens prt
            SET used = TRUE, used_at = NOW()
            FROM users u
            WHERE prt.id = $1
              AND prt.user_id = u.id 
              AND u.tenant_id = $2
            "#,
        )
        .bind(id.0)
        .bind(tenant_id.0)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to mark password reset token as used");
            AppError::database(format!("Failed to mark token as used: {}", e))
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("Password reset token not found"));
        }

        debug!(token_id = %id, "Password reset token marked as used");
        Ok(())
    }

    async fn delete_by_user_id(&self, user_id: &UserId, tenant_id: &TenantId) -> AppResult<()> {
        debug!(user_id = %user_id, tenant_id = %tenant_id, "Deleting password reset tokens for user");

        sqlx::query(
            r#"
            DELETE FROM password_reset_tokens prt
            USING users u
            WHERE prt.user_id = $1
              AND prt.user_id = u.id 
              AND u.tenant_id = $2
            "#,
        )
        .bind(user_id.0)
        .bind(tenant_id.0)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to delete password reset tokens");
            AppError::database(format!("Failed to delete tokens: {}", e))
        })?;

        debug!(user_id = %user_id, "Password reset tokens deleted");
        Ok(())
    }

    async fn delete_expired(&self, tenant_id: &TenantId) -> AppResult<u64> {
        debug!(tenant_id = %tenant_id, "Deleting expired password reset tokens");

        let result = sqlx::query(
            r#"
            DELETE FROM password_reset_tokens prt
            USING users u
            WHERE prt.expires_at < NOW() 
              AND prt.user_id = u.id 
              AND u.tenant_id = $1
            "#,
        )
        .bind(tenant_id.0)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to delete expired tokens");
            AppError::database(format!("Failed to delete expired tokens: {}", e))
        })?;

        let deleted = result.rows_affected();
        debug!(deleted = deleted, "Expired password reset tokens deleted");
        Ok(deleted)
    }

    async fn delete_all_expired(&self) -> AppResult<u64> {
        debug!("Deleting all expired password reset tokens");

        let result = sqlx::query(
            r#"
            DELETE FROM password_reset_tokens
            WHERE expires_at < NOW()
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to delete all expired tokens");
            AppError::database(format!("Failed to delete all expired tokens: {}", e))
        })?;

        let deleted = result.rows_affected();
        debug!(
            deleted = deleted,
            "All expired password reset tokens deleted"
        );
        Ok(deleted)
    }

    async fn count_unused_by_user_id(
        &self,
        user_id: &UserId,
        tenant_id: &TenantId,
    ) -> AppResult<i64> {
        debug!(user_id = %user_id, tenant_id = %tenant_id, "Counting unused password reset tokens");

        let row: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) 
            FROM password_reset_tokens prt
            INNER JOIN users u ON prt.user_id = u.id
            WHERE prt.user_id = $1
              AND u.tenant_id = $2
              AND prt.used = FALSE 
              AND prt.expires_at > NOW()
            "#,
        )
        .bind(user_id.0)
        .bind(tenant_id.0)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to count unused tokens");
            AppError::database(format!("Failed to count unused tokens: {}", e))
        })?;

        Ok(row.0)
    }
}
