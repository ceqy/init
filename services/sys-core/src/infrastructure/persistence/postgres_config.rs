//! PostgreSQL Config 仓储实现

use async_trait::async_trait;
use chrono::NaiveDateTime;
use sqlx::{FromRow, PgPool, Row};
use uuid::Uuid;

use crate::domain::config_entity::*;
use crate::domain::repositories::ConfigRepository;
use crate::error::{ServiceError, ServiceResult};

// ============================================================================
// Row 映射
// ============================================================================

#[derive(FromRow)]
struct ConfigRow {
    id: Uuid,
    key: String,
    name: String,
    localized_name: Option<serde_json::Value>,
    description: String,
    group_id: Option<Uuid>,
    value_type: i16,
    value: String,
    default_value: String,
    is_required: bool,
    is_encrypted: bool,
    validation_rule: String,
    allowed_values: Option<serde_json::Value>,
    min_value: Option<f64>,
    max_value: Option<f64>,
    scope: i16,
    scope_value: String,
    is_active: bool,
    is_readonly: bool,
    created_by: String,
    created_at: NaiveDateTime,
    updated_by: String,
    updated_at: NaiveDateTime,
}

impl TryFrom<ConfigRow> for Config {
    type Error = ServiceError;

    fn try_from(row: ConfigRow) -> Result<Self, Self::Error> {
        let localized_name = row
            .localized_name
            .map(|v| serde_json::from_value::<LocalizedText>(v))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to parse localized_name: {}", e)))?;

        let allowed_values: Vec<String> = row
            .allowed_values
            .map(|v| serde_json::from_value(v))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to parse allowed_values: {}", e)))?
            .unwrap_or_default();

        let value_type = ConfigValueType::from_i16(row.value_type)
            .unwrap_or(ConfigValueType::String);

        let scope = ConfigScope::from_i16(row.scope)
            .unwrap_or(ConfigScope::Global);

        Ok(Config {
            id: row.id,
            key: row.key,
            name: row.name,
            localized_name,
            description: row.description,
            group_id: row.group_id,
            value_type,
            value: row.value,
            default_value: row.default_value,
            is_required: row.is_required,
            is_encrypted: row.is_encrypted,
            validation_rule: row.validation_rule,
            allowed_values,
            min_value: row.min_value,
            max_value: row.max_value,
            scope,
            scope_value: row.scope_value,
            is_active: row.is_active,
            is_readonly: row.is_readonly,
            created_by: row.created_by,
            created_at: row.created_at,
            updated_by: row.updated_by,
            updated_at: row.updated_at,
        })
    }
}

#[derive(FromRow)]
struct ConfigGroupRow {
    id: Uuid,
    code: String,
    name: String,
    localized_name: Option<serde_json::Value>,
    description: String,
    parent_id: Option<Uuid>,
    sort_order: i32,
    created_by: String,
    created_at: NaiveDateTime,
    updated_by: String,
    updated_at: NaiveDateTime,
}

impl TryFrom<ConfigGroupRow> for ConfigGroup {
    type Error = ServiceError;

    fn try_from(row: ConfigGroupRow) -> Result<Self, Self::Error> {
        let localized_name = row
            .localized_name
            .map(|v| serde_json::from_value::<LocalizedText>(v))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to parse localized_name: {}", e)))?;

        Ok(ConfigGroup {
            id: row.id,
            code: row.code,
            name: row.name,
            localized_name,
            description: row.description,
            parent_id: row.parent_id,
            sort_order: row.sort_order,
            created_by: row.created_by,
            created_at: row.created_at,
            updated_by: row.updated_by,
            updated_at: row.updated_at,
        })
    }
}

#[derive(FromRow)]
struct ChangeRecordRow {
    id: Uuid,
    config_id: Uuid,
    change_type: String,
    field_name: String,
    old_value: String,
    new_value: String,
    changed_by: String,
    changed_at: NaiveDateTime,
    change_reason: String,
}

impl From<ChangeRecordRow> for ConfigChangeRecord {
    fn from(row: ChangeRecordRow) -> Self {
        ConfigChangeRecord {
            id: row.id,
            config_id: row.config_id,
            change_type: row.change_type,
            field_name: row.field_name,
            old_value: row.old_value,
            new_value: row.new_value,
            changed_by: row.changed_by,
            changed_at: row.changed_at,
            change_reason: row.change_reason,
        }
    }
}

// ============================================================================
// Repository 实现
// ============================================================================

pub struct PostgresConfigRepository {
    pool: PgPool,
}

impl PostgresConfigRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ConfigRepository for PostgresConfigRepository {
    // ---- Config CRUD ----

    async fn find_config_by_id(&self, id: Uuid) -> ServiceResult<Option<Config>> {
        let row = sqlx::query_as::<_, ConfigRow>(
            r#"
            SELECT id, key, name, localized_name, description, group_id,
                   value_type, value, default_value,
                   is_required, is_encrypted, validation_rule, allowed_values,
                   min_value, max_value, scope, scope_value,
                   is_active, is_readonly,
                   created_by, created_at, updated_by, updated_at
            FROM configs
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

    async fn find_config_by_key(
        &self,
        key: &str,
        scope: ConfigScope,
        scope_value: &str,
    ) -> ServiceResult<Option<Config>> {
        let row = sqlx::query_as::<_, ConfigRow>(
            r#"
            SELECT id, key, name, localized_name, description, group_id,
                   value_type, value, default_value,
                   is_required, is_encrypted, validation_rule, allowed_values,
                   min_value, max_value, scope, scope_value,
                   is_active, is_readonly,
                   created_by, created_at, updated_by, updated_at
            FROM configs
            WHERE key = $1 AND scope = $2 AND scope_value = $3
            "#,
        )
        .bind(key)
        .bind(scope.as_i16())
        .bind(scope_value)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => Ok(Some(r.try_into()?)),
            None => Ok(None),
        }
    }

    async fn save_config(&self, config: &Config) -> ServiceResult<()> {
        let localized_name_json = config
            .localized_name
            .as_ref()
            .map(|l| serde_json::to_value(l))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to serialize localized_name: {}", e)))?;

        let allowed_values_json = if config.allowed_values.is_empty() {
            None
        } else {
            Some(
                serde_json::to_value(&config.allowed_values)
                    .map_err(|e| ServiceError::Internal(format!("Failed to serialize allowed_values: {}", e)))?,
            )
        };

        sqlx::query(
            r#"
            INSERT INTO configs (
                id, key, name, localized_name, description, group_id,
                value_type, value, default_value,
                is_required, is_encrypted, validation_rule, allowed_values,
                min_value, max_value, scope, scope_value,
                is_active, is_readonly,
                created_by, created_at, updated_by, updated_at
            )
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23)
            "#,
        )
        .bind(config.id)
        .bind(&config.key)
        .bind(&config.name)
        .bind(&localized_name_json)
        .bind(&config.description)
        .bind(config.group_id)
        .bind(config.value_type.as_i16())
        .bind(&config.value)
        .bind(&config.default_value)
        .bind(config.is_required)
        .bind(config.is_encrypted)
        .bind(&config.validation_rule)
        .bind(&allowed_values_json)
        .bind(config.min_value)
        .bind(config.max_value)
        .bind(config.scope.as_i16())
        .bind(&config.scope_value)
        .bind(config.is_active)
        .bind(config.is_readonly)
        .bind(&config.created_by)
        .bind(config.created_at)
        .bind(&config.updated_by)
        .bind(config.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn update_config(&self, config: &Config) -> ServiceResult<()> {
        let localized_name_json = config
            .localized_name
            .as_ref()
            .map(|l| serde_json::to_value(l))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to serialize localized_name: {}", e)))?;

        sqlx::query(
            r#"
            UPDATE configs SET
                name = $2, localized_name = $3, description = $4,
                value = $5, is_active = $6,
                updated_by = $7, updated_at = $8
            WHERE id = $1
            "#,
        )
        .bind(config.id)
        .bind(&config.name)
        .bind(&localized_name_json)
        .bind(&config.description)
        .bind(&config.value)
        .bind(config.is_active)
        .bind(&config.updated_by)
        .bind(config.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete_config(&self, id: Uuid) -> ServiceResult<()> {
        sqlx::query("DELETE FROM configs WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_configs(
        &self,
        group_id: Option<Uuid>,
        scope: Option<ConfigScope>,
        scope_value: Option<&str>,
        is_active: Option<bool>,
        search_term: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> ServiceResult<Vec<Config>> {
        let search_pattern = search_term.map(|s| format!("%{}%", s));

        let rows = sqlx::query_as::<_, ConfigRow>(
            r#"
            SELECT id, key, name, localized_name, description, group_id,
                   value_type, value, default_value,
                   is_required, is_encrypted, validation_rule, allowed_values,
                   min_value, max_value, scope, scope_value,
                   is_active, is_readonly,
                   created_by, created_at, updated_by, updated_at
            FROM configs
            WHERE ($1::uuid IS NULL OR group_id = $1)
              AND ($2::smallint IS NULL OR scope = $2)
              AND ($3::text IS NULL OR scope_value = $3)
              AND ($4::boolean IS NULL OR is_active = $4)
              AND ($5::text IS NULL OR (key ILIKE $5 OR name ILIKE $5))
            ORDER BY key ASC
            LIMIT $6 OFFSET $7
            "#,
        )
        .bind(group_id)
        .bind(scope.map(|s| s.as_i16()))
        .bind(scope_value)
        .bind(is_active)
        .bind(&search_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|r| r.try_into()).collect()
    }

    async fn count_configs(
        &self,
        group_id: Option<Uuid>,
        scope: Option<ConfigScope>,
        scope_value: Option<&str>,
        is_active: Option<bool>,
        search_term: Option<&str>,
    ) -> ServiceResult<i64> {
        let search_pattern = search_term.map(|s| format!("%{}%", s));

        let row = sqlx::query(
            r#"
            SELECT COUNT(*) as cnt
            FROM configs
            WHERE ($1::uuid IS NULL OR group_id = $1)
              AND ($2::smallint IS NULL OR scope = $2)
              AND ($3::text IS NULL OR scope_value = $3)
              AND ($4::boolean IS NULL OR is_active = $4)
              AND ($5::text IS NULL OR (key ILIKE $5 OR name ILIKE $5))
            "#,
        )
        .bind(group_id)
        .bind(scope.map(|s| s.as_i16()))
        .bind(scope_value)
        .bind(is_active)
        .bind(&search_pattern)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.get::<i64, _>("cnt"))
    }

    async fn batch_get_configs(
        &self,
        keys: &[String],
        scope: ConfigScope,
        scope_value: &str,
    ) -> ServiceResult<Vec<Config>> {
        let rows = sqlx::query_as::<_, ConfigRow>(
            r#"
            SELECT id, key, name, localized_name, description, group_id,
                   value_type, value, default_value,
                   is_required, is_encrypted, validation_rule, allowed_values,
                   min_value, max_value, scope, scope_value,
                   is_active, is_readonly,
                   created_by, created_at, updated_by, updated_at
            FROM configs
            WHERE key = ANY($1) AND scope = $2 AND scope_value = $3
            "#,
        )
        .bind(keys)
        .bind(scope.as_i16())
        .bind(scope_value)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|r| r.try_into()).collect()
    }

    async fn batch_update_configs(&self, configs: &[Config]) -> ServiceResult<()> {
        let mut tx = self.pool.begin().await?;

        for config in configs {
            let localized_name_json = config
                .localized_name
                .as_ref()
                .map(|l| serde_json::to_value(l))
                .transpose()
                .map_err(|e| {
                    ServiceError::Internal(format!("Failed to serialize localized_name: {}", e))
                })?;

            sqlx::query(
                r#"
                UPDATE configs SET
                    name = $2, localized_name = $3, description = $4,
                    value = $5, is_active = $6,
                    updated_by = $7, updated_at = $8
                WHERE id = $1
                "#,
            )
            .bind(config.id)
            .bind(&config.name)
            .bind(&localized_name_json)
            .bind(&config.description)
            .bind(&config.value)
            .bind(config.is_active)
            .bind(&config.updated_by)
            .bind(config.updated_at)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    // ---- ConfigGroup CRUD ----

    async fn find_group_by_id(&self, id: Uuid) -> ServiceResult<Option<ConfigGroup>> {
        let row = sqlx::query_as::<_, ConfigGroupRow>(
            r#"
            SELECT id, code, name, localized_name, description, parent_id, sort_order,
                   created_by, created_at, updated_by, updated_at
            FROM config_groups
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

    async fn find_group_by_code(&self, code: &str) -> ServiceResult<Option<ConfigGroup>> {
        let row = sqlx::query_as::<_, ConfigGroupRow>(
            r#"
            SELECT id, code, name, localized_name, description, parent_id, sort_order,
                   created_by, created_at, updated_by, updated_at
            FROM config_groups
            WHERE code = $1
            "#,
        )
        .bind(code)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => Ok(Some(r.try_into()?)),
            None => Ok(None),
        }
    }

    async fn save_group(&self, group: &ConfigGroup) -> ServiceResult<()> {
        let localized_name_json = group
            .localized_name
            .as_ref()
            .map(|l| serde_json::to_value(l))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to serialize localized_name: {}", e)))?;

        sqlx::query(
            r#"
            INSERT INTO config_groups (id, code, name, localized_name, description, parent_id, sort_order,
                                       created_by, created_at, updated_by, updated_at)
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
            "#,
        )
        .bind(group.id)
        .bind(&group.code)
        .bind(&group.name)
        .bind(&localized_name_json)
        .bind(&group.description)
        .bind(group.parent_id)
        .bind(group.sort_order)
        .bind(&group.created_by)
        .bind(group.created_at)
        .bind(&group.updated_by)
        .bind(group.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn update_group(&self, group: &ConfigGroup) -> ServiceResult<()> {
        let localized_name_json = group
            .localized_name
            .as_ref()
            .map(|l| serde_json::to_value(l))
            .transpose()
            .map_err(|e| ServiceError::Internal(format!("Failed to serialize localized_name: {}", e)))?;

        sqlx::query(
            r#"
            UPDATE config_groups SET
                name = $2, localized_name = $3, description = $4, sort_order = $5,
                updated_by = $6, updated_at = $7
            WHERE id = $1
            "#,
        )
        .bind(group.id)
        .bind(&group.name)
        .bind(&localized_name_json)
        .bind(&group.description)
        .bind(group.sort_order)
        .bind(&group.updated_by)
        .bind(group.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn list_groups(
        &self,
        parent_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> ServiceResult<Vec<ConfigGroup>> {
        let rows = sqlx::query_as::<_, ConfigGroupRow>(
            r#"
            SELECT id, code, name, localized_name, description, parent_id, sort_order,
                   created_by, created_at, updated_by, updated_at
            FROM config_groups
            WHERE ($1::uuid IS NULL AND parent_id IS NULL) OR parent_id = $1
            ORDER BY sort_order ASC, code ASC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(parent_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|r| r.try_into()).collect()
    }

    async fn count_groups(&self, parent_id: Option<Uuid>) -> ServiceResult<i64> {
        let row = sqlx::query(
            r#"
            SELECT COUNT(*) as cnt
            FROM config_groups
            WHERE ($1::uuid IS NULL AND parent_id IS NULL) OR parent_id = $1
            "#,
        )
        .bind(parent_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.get::<i64, _>("cnt"))
    }

    async fn find_children_groups(&self, parent_id: Uuid) -> ServiceResult<Vec<ConfigGroup>> {
        let rows = sqlx::query_as::<_, ConfigGroupRow>(
            r#"
            SELECT id, code, name, localized_name, description, parent_id, sort_order,
                   created_by, created_at, updated_by, updated_at
            FROM config_groups
            WHERE parent_id = $1
            ORDER BY sort_order ASC, code ASC
            "#,
        )
        .bind(parent_id)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|r| r.try_into()).collect()
    }

    // ---- 变更历史 ----

    async fn save_change_record(&self, record: &ConfigChangeRecord) -> ServiceResult<()> {
        sqlx::query(
            r#"
            INSERT INTO config_change_history (id, config_id, change_type, field_name, old_value, new_value, changed_by, changed_at, change_reason)
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
            "#,
        )
        .bind(record.id)
        .bind(record.config_id)
        .bind(&record.change_type)
        .bind(&record.field_name)
        .bind(&record.old_value)
        .bind(&record.new_value)
        .bind(&record.changed_by)
        .bind(record.changed_at)
        .bind(&record.change_reason)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn list_change_history(
        &self,
        config_id: Uuid,
        from: Option<NaiveDateTime>,
        to: Option<NaiveDateTime>,
        limit: i64,
        offset: i64,
    ) -> ServiceResult<Vec<ConfigChangeRecord>> {
        let rows = sqlx::query_as::<_, ChangeRecordRow>(
            r#"
            SELECT id, config_id, change_type, field_name, old_value, new_value, changed_by, changed_at, change_reason
            FROM config_change_history
            WHERE config_id = $1
              AND ($2::timestamptz IS NULL OR changed_at >= $2)
              AND ($3::timestamptz IS NULL OR changed_at <= $3)
            ORDER BY changed_at DESC
            LIMIT $4 OFFSET $5
            "#,
        )
        .bind(config_id)
        .bind(from)
        .bind(to)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    async fn count_change_history(
        &self,
        config_id: Uuid,
        from: Option<NaiveDateTime>,
        to: Option<NaiveDateTime>,
    ) -> ServiceResult<i64> {
        let row = sqlx::query(
            r#"
            SELECT COUNT(*) as cnt
            FROM config_change_history
            WHERE config_id = $1
              AND ($2::timestamptz IS NULL OR changed_at >= $2)
              AND ($3::timestamptz IS NULL OR changed_at <= $3)
            "#,
        )
        .bind(config_id)
        .bind(from)
        .bind(to)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.get::<i64, _>("cnt"))
    }
}
