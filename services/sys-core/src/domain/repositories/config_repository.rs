//! Config 仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::config_entity::{Config, ConfigChangeRecord, ConfigGroup, ConfigScope};
use crate::error::ServiceResult;

#[async_trait]
#[allow(clippy::too_many_arguments)]
pub trait ConfigRepository: Send + Sync {
    // ---- Config CRUD ----

    async fn find_config_by_id(&self, id: Uuid) -> ServiceResult<Option<Config>>;

    async fn find_config_by_key(
        &self,
        key: &str,
        scope: ConfigScope,
        scope_value: &str,
    ) -> ServiceResult<Option<Config>>;

    async fn save_config(&self, config: &Config) -> ServiceResult<()>;

    async fn update_config(&self, config: &Config) -> ServiceResult<()>;

    async fn delete_config(&self, id: Uuid) -> ServiceResult<()>;

    async fn list_configs(
        &self,
        group_id: Option<Uuid>,
        scope: Option<ConfigScope>,
        scope_value: Option<&str>,
        is_active: Option<bool>,
        search_term: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> ServiceResult<Vec<Config>>;

    async fn count_configs(
        &self,
        group_id: Option<Uuid>,
        scope: Option<ConfigScope>,
        scope_value: Option<&str>,
        is_active: Option<bool>,
        search_term: Option<&str>,
    ) -> ServiceResult<i64>;

    async fn batch_get_configs(
        &self,
        keys: &[String],
        scope: ConfigScope,
        scope_value: &str,
    ) -> ServiceResult<Vec<Config>>;

    async fn batch_update_configs(&self, configs: &[Config]) -> ServiceResult<()>;

    // ---- ConfigGroup CRUD ----

    async fn find_group_by_id(&self, id: Uuid) -> ServiceResult<Option<ConfigGroup>>;

    async fn find_group_by_code(&self, code: &str) -> ServiceResult<Option<ConfigGroup>>;

    async fn save_group(&self, group: &ConfigGroup) -> ServiceResult<()>;

    async fn update_group(&self, group: &ConfigGroup) -> ServiceResult<()>;

    async fn list_groups(
        &self,
        parent_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> ServiceResult<Vec<ConfigGroup>>;

    async fn count_groups(&self, parent_id: Option<Uuid>) -> ServiceResult<i64>;

    async fn find_children_groups(&self, parent_id: Uuid) -> ServiceResult<Vec<ConfigGroup>>;

    // ---- 变更历史 ----

    async fn save_change_record(&self, record: &ConfigChangeRecord) -> ServiceResult<()>;

    async fn list_change_history(
        &self,
        config_id: Uuid,
        from: Option<chrono::NaiveDateTime>,
        to: Option<chrono::NaiveDateTime>,
        limit: i64,
        offset: i64,
    ) -> ServiceResult<Vec<ConfigChangeRecord>>;

    async fn count_change_history(
        &self,
        config_id: Uuid,
        from: Option<chrono::NaiveDateTime>,
        to: Option<chrono::NaiveDateTime>,
    ) -> ServiceResult<i64>;
}
