//! PostgreSQL NumberRange 仓储实现

use async_trait::async_trait;
use chrono::NaiveDateTime;
use sqlx::{FromRow, PgPool, Row};
use uuid::Uuid;

use crate::domain::number_range::*;
use crate::domain::repositories::NumberRangeRepository;
use crate::error::{ServiceError, ServiceResult};

// ============================================================================
// Row 映射
// ============================================================================

#[derive(FromRow)]
struct NumberRangeRow {
    id: Uuid,
    object_type: String,
    subobject: String,
    fiscal_year: String,
    prefix: String,
    suffix: String,
    number_length: i32,
    from_number: i64,
    to_number: i64,
    current_number: i64,
    external_numbering: bool,
    pattern: Option<serde_json::Value>,
    year_dependent: bool,
    month_dependent: bool,
    auto_reset: bool,
    reset_frequency: i16,
    status: i16,
    warning_threshold: i64,
    last_used_at: Option<NaiveDateTime>,
    created_by: String,
    created_at: NaiveDateTime,
    updated_by: String,
    updated_at: NaiveDateTime,
}

impl TryFrom<NumberRangeRow> for NumberRange {
    type Error = ServiceError;

    fn try_from(row: NumberRangeRow) -> Result<Self, Self::Error> {
        let pattern = row
            .pattern
            .map(|v| serde_json::from_value::<NumberingPattern>(v))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to parse pattern: {}", e)))?;

        let status = NumberRangeStatus::from_i16(row.status)
            .unwrap_or(NumberRangeStatus::Active);

        let reset_frequency = ResetFrequency::from_i16(row.reset_frequency)
            .unwrap_or(ResetFrequency::Never);

        Ok(NumberRange {
            id: row.id,
            object_type: row.object_type,
            subobject: row.subobject,
            fiscal_year: row.fiscal_year,
            prefix: row.prefix,
            suffix: row.suffix,
            number_length: row.number_length,
            from_number: row.from_number,
            to_number: row.to_number,
            current_number: row.current_number,
            external_numbering: row.external_numbering,
            pattern,
            year_dependent: row.year_dependent,
            month_dependent: row.month_dependent,
            auto_reset: row.auto_reset,
            reset_frequency,
            status,
            warning_threshold: row.warning_threshold,
            last_used_at: row.last_used_at,
            created_by: row.created_by,
            created_at: row.created_at,
            updated_by: row.updated_by,
            updated_at: row.updated_at,
        })
    }
}

#[derive(FromRow)]
struct ReservationRow {
    id: Uuid,
    number_range_id: Uuid,
    number: String,
    reserved_by: String,
    reserved_at: NaiveDateTime,
    expires_at: NaiveDateTime,
    status: i16,
}

impl TryFrom<ReservationRow> for NumberReservation {
    type Error = ServiceError;

    fn try_from(row: ReservationRow) -> Result<Self, Self::Error> {
        let status = ReservationStatus::from_i16(row.status)
            .unwrap_or(ReservationStatus::Active);
        Ok(NumberReservation {
            id: row.id,
            number_range_id: row.number_range_id,
            number: row.number,
            reserved_by: row.reserved_by,
            reserved_at: row.reserved_at,
            expires_at: row.expires_at,
            status,
        })
    }
}

// ============================================================================
// Repository 实现
// ============================================================================

pub struct PostgresNumberRangeRepository {
    pool: PgPool,
}

impl PostgresNumberRangeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl NumberRangeRepository for PostgresNumberRangeRepository {
    async fn find_by_id(&self, id: Uuid) -> ServiceResult<Option<NumberRange>> {
        let row = sqlx::query_as::<_, NumberRangeRow>(
            r#"
            SELECT id, object_type, subobject, fiscal_year,
                   prefix, suffix, number_length, from_number, to_number, current_number,
                   external_numbering, pattern, year_dependent, month_dependent,
                   auto_reset, reset_frequency, status, warning_threshold, last_used_at,
                   created_by, created_at, updated_by, updated_at
            FROM number_ranges
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => Ok(Some(r.try_into()?)),
            None => Ok(None),
        }
    }

    async fn find_by_key(
        &self,
        object_type: &str,
        subobject: &str,
        fiscal_year: &str,
    ) -> ServiceResult<Option<NumberRange>> {
        let row = sqlx::query_as::<_, NumberRangeRow>(
            r#"
            SELECT id, object_type, subobject, fiscal_year,
                   prefix, suffix, number_length, from_number, to_number, current_number,
                   external_numbering, pattern, year_dependent, month_dependent,
                   auto_reset, reset_frequency, status, warning_threshold, last_used_at,
                   created_by, created_at, updated_by, updated_at
            FROM number_ranges
            WHERE object_type = $1 AND subobject = $2 AND fiscal_year = $3
            "#,
        )
        .bind(object_type)
        .bind(subobject)
        .bind(fiscal_year)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => Ok(Some(r.try_into()?)),
            None => Ok(None),
        }
    }

    async fn save(&self, nr: &NumberRange) -> ServiceResult<()> {
        let pattern_json = nr
            .pattern
            .as_ref()
            .map(|p| serde_json::to_value(p))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to serialize pattern: {}", e)))?;

        sqlx::query(
            r#"
            INSERT INTO number_ranges (
                id, object_type, subobject, fiscal_year,
                prefix, suffix, number_length, from_number, to_number, current_number,
                external_numbering, pattern, year_dependent, month_dependent,
                auto_reset, reset_frequency, status, warning_threshold, last_used_at,
                created_by, created_at, updated_by, updated_at
            )
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23)
            "#,
        )
        .bind(nr.id)
        .bind(&nr.object_type)
        .bind(&nr.subobject)
        .bind(&nr.fiscal_year)
        .bind(&nr.prefix)
        .bind(&nr.suffix)
        .bind(nr.number_length)
        .bind(nr.from_number)
        .bind(nr.to_number)
        .bind(nr.current_number)
        .bind(nr.external_numbering)
        .bind(&pattern_json)
        .bind(nr.year_dependent)
        .bind(nr.month_dependent)
        .bind(nr.auto_reset)
        .bind(nr.reset_frequency.as_i16())
        .bind(nr.status.as_i16())
        .bind(nr.warning_threshold)
        .bind(nr.last_used_at)
        .bind(&nr.created_by)
        .bind(nr.created_at)
        .bind(&nr.updated_by)
        .bind(nr.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn update(&self, nr: &NumberRange) -> ServiceResult<()> {
        let pattern_json = nr
            .pattern
            .as_ref()
            .map(|p| serde_json::to_value(p))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to serialize pattern: {}", e)))?;

        sqlx::query(
            r#"
            UPDATE number_ranges SET
                prefix = $2, suffix = $3, to_number = $4, current_number = $5,
                pattern = $6, status = $7, warning_threshold = $8, last_used_at = $9,
                updated_by = $10, updated_at = $11
            WHERE id = $1
            "#,
        )
        .bind(nr.id)
        .bind(&nr.prefix)
        .bind(&nr.suffix)
        .bind(nr.to_number)
        .bind(nr.current_number)
        .bind(&pattern_json)
        .bind(nr.status.as_i16())
        .bind(nr.warning_threshold)
        .bind(nr.last_used_at)
        .bind(&nr.updated_by)
        .bind(nr.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> ServiceResult<()> {
        sqlx::query("DELETE FROM number_ranges WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        object_type: Option<&str>,
        subobject: Option<&str>,
        status: Option<NumberRangeStatus>,
        limit: i64,
        offset: i64,
    ) -> ServiceResult<Vec<NumberRange>> {
        let rows = sqlx::query_as::<_, NumberRangeRow>(
            r#"
            SELECT id, object_type, subobject, fiscal_year,
                   prefix, suffix, number_length, from_number, to_number, current_number,
                   external_numbering, pattern, year_dependent, month_dependent,
                   auto_reset, reset_frequency, status, warning_threshold, last_used_at,
                   created_by, created_at, updated_by, updated_at
            FROM number_ranges
            WHERE ($1::text IS NULL OR object_type = $1)
              AND ($2::text IS NULL OR subobject = $2)
              AND ($3::smallint IS NULL OR status = $3)
            ORDER BY created_at DESC
            LIMIT $4 OFFSET $5
            "#,
        )
        .bind(object_type)
        .bind(subobject)
        .bind(status.map(|s| s.as_i16()))
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|r| r.try_into()).collect()
    }

    async fn count(
        &self,
        object_type: Option<&str>,
        subobject: Option<&str>,
        status: Option<NumberRangeStatus>,
    ) -> ServiceResult<i64> {
        let row = sqlx::query(
            r#"
            SELECT COUNT(*) as cnt
            FROM number_ranges
            WHERE ($1::text IS NULL OR object_type = $1)
              AND ($2::text IS NULL OR subobject = $2)
              AND ($3::smallint IS NULL OR status = $3)
            "#,
        )
        .bind(object_type)
        .bind(subobject)
        .bind(status.map(|s| s.as_i16()))
        .fetch_one(&self.pool)
        .await?;

        Ok(row.get::<i64, _>("cnt"))
    }

    // ---- 原子取号 ----

    async fn get_next_number(&self, id: Uuid) -> ServiceResult<(NumberRange, i64)> {
        let mut tx = self.pool.begin().await?;

        // SELECT FOR UPDATE 锁定行
        let row = sqlx::query_as::<_, NumberRangeRow>(
            r#"
            SELECT id, object_type, subobject, fiscal_year,
                   prefix, suffix, number_length, from_number, to_number, current_number,
                   external_numbering, pattern, year_dependent, month_dependent,
                   auto_reset, reset_frequency, status, warning_threshold, last_used_at,
                   created_by, created_at, updated_by, updated_at
            FROM number_ranges
            WHERE id = $1
            FOR UPDATE
            "#,
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;

        let row = row.ok_or_else(|| ServiceError::NotFound(format!("NumberRange {} not found", id)))?;
        let mut nr: NumberRange = row.try_into()?;

        if nr.status == NumberRangeStatus::Inactive {
            return Err(ServiceError::InvalidInput("Number range is inactive".into()));
        }

        if nr.current_number >= nr.to_number {
            return Err(ServiceError::ResourceExhausted(format!(
                "Number range {} is exhausted",
                id
            )));
        }

        let next = nr.current_number + 1;
        let now = chrono::Utc::now().naive_utc();

        sqlx::query(
            r#"
            UPDATE number_ranges
            SET current_number = $2, last_used_at = $3, updated_at = $3
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(next)
        .bind(now)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        nr.current_number = next;
        nr.last_used_at = Some(now);
        nr.updated_at = now;

        Ok((nr, next))
    }

    async fn get_next_numbers(
        &self,
        id: Uuid,
        quantity: i32,
    ) -> ServiceResult<(NumberRange, Vec<i64>)> {
        if quantity <= 0 {
            return Err(ServiceError::InvalidInput("quantity must be > 0".into()));
        }

        let mut tx = self.pool.begin().await?;

        let row = sqlx::query_as::<_, NumberRangeRow>(
            r#"
            SELECT id, object_type, subobject, fiscal_year,
                   prefix, suffix, number_length, from_number, to_number, current_number,
                   external_numbering, pattern, year_dependent, month_dependent,
                   auto_reset, reset_frequency, status, warning_threshold, last_used_at,
                   created_by, created_at, updated_by, updated_at
            FROM number_ranges
            WHERE id = $1
            FOR UPDATE
            "#,
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;

        let row = row.ok_or_else(|| ServiceError::NotFound(format!("NumberRange {} not found", id)))?;
        let mut nr: NumberRange = row.try_into()?;

        if nr.status == NumberRangeStatus::Inactive {
            return Err(ServiceError::InvalidInput("Number range is inactive".into()));
        }

        let available = nr.to_number - nr.current_number;
        if (quantity as i64) > available {
            return Err(ServiceError::ResourceExhausted(format!(
                "Not enough numbers: requested {}, available {}",
                quantity, available
            )));
        }

        let start = nr.current_number + 1;
        let end = nr.current_number + quantity as i64;
        let numbers: Vec<i64> = (start..=end).collect();
        let now = chrono::Utc::now().naive_utc();

        sqlx::query(
            r#"
            UPDATE number_ranges
            SET current_number = $2, last_used_at = $3, updated_at = $3
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(end)
        .bind(now)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        nr.current_number = end;
        nr.last_used_at = Some(now);
        nr.updated_at = now;

        Ok((nr, numbers))
    }

    async fn reset_current_number(&self, id: Uuid, reset_to: i64) -> ServiceResult<()> {
        let now = chrono::Utc::now().naive_utc();
        let result = sqlx::query(
            r#"
            UPDATE number_ranges
            SET current_number = $2, updated_at = $3
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(reset_to)
        .bind(now)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(ServiceError::NotFound(format!("NumberRange {} not found", id)));
        }
        Ok(())
    }

    // ---- 预留 ----

    async fn save_reservation(&self, r: &NumberReservation) -> ServiceResult<()> {
        sqlx::query(
            r#"
            INSERT INTO number_reservations (id, number_range_id, number, reserved_by, reserved_at, expires_at, status)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(r.id)
        .bind(r.number_range_id)
        .bind(&r.number)
        .bind(&r.reserved_by)
        .bind(r.reserved_at)
        .bind(r.expires_at)
        .bind(r.status.as_i16())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn find_reservation_by_id(&self, id: Uuid) -> ServiceResult<Option<NumberReservation>> {
        let row = sqlx::query_as::<_, ReservationRow>(
            r#"
            SELECT id, number_range_id, number, reserved_by, reserved_at, expires_at, status
            FROM number_reservations
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => Ok(Some(r.try_into()?)),
            None => Ok(None),
        }
    }

    async fn release_reservation(&self, id: Uuid) -> ServiceResult<()> {
        let result = sqlx::query(
            r#"
            UPDATE number_reservations
            SET status = $2
            WHERE id = $1 AND status = 1
            "#,
        )
        .bind(id)
        .bind(ReservationStatus::Released.as_i16())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(ServiceError::NotFound(format!(
                "Active reservation {} not found",
                id
            )));
        }
        Ok(())
    }
}
