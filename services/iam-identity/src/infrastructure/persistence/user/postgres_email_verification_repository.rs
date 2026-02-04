//! PostgreSQL 邮箱验证仓储实现

use async_trait::async_trait;
use common::{TenantId, UserId};
use errors::{AppError, AppResult};
use sqlx::PgPool;
use tracing::{debug, warn};

use crate::domain::repositories::user::EmailVerificationRepository;
use crate::domain::user::{EmailVerification, EmailVerificationId, EmailVerificationStatus};

/// PostgreSQL 邮箱验证仓储
pub struct PostgresEmailVerificationRepository {
    pool: PgPool,
}

/// 数据库行模型
#[derive(sqlx::FromRow)]
pub struct EmailVerificationRow {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub tenant_id: uuid::Uuid,
    pub email: String,
    pub code: String,
    pub status: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub verified_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl EmailVerificationRow {
    pub fn into_verification(self) -> EmailVerification {
        EmailVerification {
            id: EmailVerificationId::from_uuid(self.id),
            user_id: UserId::from_uuid(self.user_id),
            tenant_id: TenantId::from_uuid(self.tenant_id),
            email: self.email,
            code: self.code,
            status: match self.status.as_str() {
                "Verified" => EmailVerificationStatus::Verified,
                "Expired" => EmailVerificationStatus::Expired,
                _ => EmailVerificationStatus::Pending,
            },
            expires_at: self.expires_at,
            verified_at: self.verified_at,
            created_at: self.created_at,
        }
    }
}

impl PostgresEmailVerificationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// 将状态枚举转换为字符串
    fn status_to_string(status: &EmailVerificationStatus) -> &'static str {
        match status {
            EmailVerificationStatus::Pending => "Pending",
            EmailVerificationStatus::Verified => "Verified",
            EmailVerificationStatus::Expired => "Expired",
        }
    }

    /// 将字符串转换为状态枚举
    fn string_to_status(s: &str) -> EmailVerificationStatus {
        match s {
            "Verified" => EmailVerificationStatus::Verified,
            "Expired" => EmailVerificationStatus::Expired,
            _ => EmailVerificationStatus::Pending,
        }
    }
}

#[async_trait]
impl EmailVerificationRepository for PostgresEmailVerificationRepository {
    async fn save(&self, verification: &EmailVerification) -> AppResult<()> {
        debug!(
            verification_id = %verification.id,
            user_id = %verification.user_id,
            email = %verification.email,
            "Saving email verification"
        );

        sqlx::query(
            r#"
            INSERT INTO email_verifications (
                id, user_id, tenant_id, email, code, status, 
                expires_at, verified_at, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(verification.id.0)
        .bind(verification.user_id.0)
        .bind(verification.tenant_id.0)
        .bind(&verification.email)
        .bind(&verification.code)
        .bind(Self::status_to_string(&verification.status))
        .bind(verification.expires_at)
        .bind(verification.verified_at)
        .bind(verification.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to save email verification");
            AppError::database(format!("Failed to save email verification: {}", e))
        })?;

        debug!(verification_id = %verification.id, "Email verification saved");
        Ok(())
    }

    async fn find_by_id(
        &self,
        id: &EmailVerificationId,
        tenant_id: &TenantId,
    ) -> AppResult<Option<EmailVerification>> {
        debug!(verification_id = %id, tenant_id = %tenant_id, "Finding email verification by ID");

        let row = sqlx::query_as::<_, EmailVerificationRow>(
            r#"
            SELECT id, user_id, tenant_id, email, code, status,
                   expires_at, verified_at, created_at
            FROM email_verifications
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id.0)
        .bind(tenant_id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to find email verification");
            AppError::database(format!("Failed to find email verification: {}", e))
        })?;

        Ok(row.map(|r| EmailVerification {
            id: EmailVerificationId::from_uuid(r.id),
            user_id: UserId::from_uuid(r.user_id),
            tenant_id: TenantId::from_uuid(r.tenant_id),
            email: r.email,
            code: r.code,
            status: Self::string_to_status(&r.status),
            expires_at: r.expires_at,
            verified_at: r.verified_at,
            created_at: r.created_at,
        }))
    }

    async fn find_latest_by_user_id(
        &self,
        user_id: &UserId,
        tenant_id: &TenantId,
    ) -> AppResult<Option<EmailVerification>> {
        debug!(user_id = %user_id, tenant_id = %tenant_id, "Finding latest email verification by user ID");

        let row = sqlx::query_as::<_, EmailVerificationRow>(
            r#"
            SELECT id, user_id, tenant_id, email, code, status,
                   expires_at, verified_at, created_at
            FROM email_verifications
            WHERE user_id = $1 AND tenant_id = $2
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(user_id.0)
        .bind(tenant_id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to find latest email verification");
            AppError::database(format!("Failed to find latest email verification: {}", e))
        })?;

        Ok(row.map(|r| EmailVerification {
            id: EmailVerificationId::from_uuid(r.id),
            user_id: UserId::from_uuid(r.user_id),
            tenant_id: TenantId::from_uuid(r.tenant_id),
            email: r.email,
            code: r.code,
            status: Self::string_to_status(&r.status),
            expires_at: r.expires_at,
            verified_at: r.verified_at,
            created_at: r.created_at,
        }))
    }

    async fn find_latest_by_email(
        &self,
        email: &str,
        tenant_id: &TenantId,
    ) -> AppResult<Option<EmailVerification>> {
        debug!(email = %email, tenant_id = %tenant_id, "Finding latest email verification by email");

        let row = sqlx::query_as::<_, EmailVerificationRow>(
            r#"
            SELECT id, user_id, tenant_id, email, code, status,
                   expires_at, verified_at, created_at
            FROM email_verifications
            WHERE email = $1 AND tenant_id = $2
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(email)
        .bind(tenant_id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to find latest email verification by email");
            AppError::database(format!("Failed to find latest email verification: {}", e))
        })?;

        Ok(row.map(|r| EmailVerification {
            id: EmailVerificationId::from_uuid(r.id),
            user_id: UserId::from_uuid(r.user_id),
            tenant_id: TenantId::from_uuid(r.tenant_id),
            email: r.email,
            code: r.code,
            status: Self::string_to_status(&r.status),
            expires_at: r.expires_at,
            verified_at: r.verified_at,
            created_at: r.created_at,
        }))
    }

    async fn update(&self, verification: &EmailVerification) -> AppResult<()> {
        debug!(verification_id = %verification.id, "Updating email verification");

        let result = sqlx::query(
            r#"
            UPDATE email_verifications
            SET status = $1, verified_at = $2
            WHERE id = $3
            "#,
        )
        .bind(Self::status_to_string(&verification.status))
        .bind(verification.verified_at)
        .bind(verification.id.0)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to update email verification");
            AppError::database(format!("Failed to update email verification: {}", e))
        })?;

        if result.rows_affected() == 0 {
            return Err(AppError::not_found("Email verification not found"));
        }

        debug!(verification_id = %verification.id, "Email verification updated");
        Ok(())
    }

    async fn delete_expired(&self, tenant_id: &TenantId) -> AppResult<u64> {
        debug!(tenant_id = %tenant_id, "Deleting expired email verifications");

        let result = sqlx::query(
            r#"
            DELETE FROM email_verifications
            WHERE tenant_id = $1 AND expires_at < NOW()
            "#,
        )
        .bind(tenant_id.0)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to delete expired email verifications");
            AppError::database(format!("Failed to delete expired verifications: {}", e))
        })?;

        let deleted = result.rows_affected();
        debug!(deleted = deleted, "Expired email verifications deleted");
        Ok(deleted)
    }

    async fn delete_all_expired(&self) -> AppResult<u64> {
        debug!("Deleting all expired email verifications");

        let result = sqlx::query(
            r#"
            DELETE FROM email_verifications
            WHERE expires_at < NOW()
            "#,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to delete all expired email verifications");
            AppError::database(format!("Failed to delete all expired verifications: {}", e))
        })?;

        let deleted = result.rows_affected();
        debug!(deleted = deleted, "All expired email verifications deleted");
        Ok(deleted)
    }

    async fn count_today_by_user(&self, user_id: &UserId, tenant_id: &TenantId) -> AppResult<i64> {
        debug!(user_id = %user_id, tenant_id = %tenant_id, "Counting today's email verifications");

        let row: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) 
            FROM email_verifications
            WHERE user_id = $1 
              AND tenant_id = $2
              AND created_at >= CURRENT_DATE
            "#,
        )
        .bind(user_id.0)
        .bind(tenant_id.0)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            warn!(error = %e, "Failed to count today's email verifications");
            AppError::database(format!("Failed to count verifications: {}", e))
        })?;

        Ok(row.0)
    }
}
