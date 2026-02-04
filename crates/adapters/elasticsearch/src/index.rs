//! Elasticsearch 索引管理

use crate::client::ElasticsearchClient;
use elasticsearch::indices::{
    IndicesCreateParts, IndicesDeleteParts, IndicesExistsParts, IndicesGetMappingParts,
    IndicesPutMappingParts, IndicesRefreshParts,
};
use errors::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tracing::{debug, info};

/// 索引设置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IndexSettings {
    /// 主分片数量
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_shards: Option<u32>,
    /// 副本数量
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_replicas: Option<u32>,
    /// 刷新间隔
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_interval: Option<String>,
    /// 最大结果窗口
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_result_window: Option<u32>,
}

impl IndexSettings {
    /// 创建新的索引设置
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置分片数量
    pub fn with_shards(mut self, shards: u32) -> Self {
        self.number_of_shards = Some(shards);
        self
    }

    /// 设置副本数量
    pub fn with_replicas(mut self, replicas: u32) -> Self {
        self.number_of_replicas = Some(replicas);
        self
    }

    /// 设置刷新间隔
    pub fn with_refresh_interval(mut self, interval: impl Into<String>) -> Self {
        self.refresh_interval = Some(interval.into());
        self
    }

    /// 设置最大结果窗口
    pub fn with_max_result_window(mut self, max: u32) -> Self {
        self.max_result_window = Some(max);
        self
    }
}

/// 字段类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    Text,
    Keyword,
    Long,
    Integer,
    Short,
    Byte,
    Double,
    Float,
    Boolean,
    Date,
    Object,
    Nested,
    #[serde(rename = "geo_point")]
    GeoPoint,
    Ip,
    Binary,
}

/// 字段映射
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldMapping {
    /// 字段类型
    #[serde(rename = "type")]
    pub field_type: FieldType,
    /// 是否索引
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<bool>,
    /// 分析器
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyzer: Option<String>,
    /// 搜索分析器
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_analyzer: Option<String>,
    /// 日期格式
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// 嵌套属性
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<Value>,
}

impl FieldMapping {
    /// 创建文本字段
    pub fn text() -> Self {
        Self {
            field_type: FieldType::Text,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: None,
            properties: None,
        }
    }

    /// 创建关键字字段
    pub fn keyword() -> Self {
        Self {
            field_type: FieldType::Keyword,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: None,
            properties: None,
        }
    }

    /// 创建长整型字段
    pub fn long() -> Self {
        Self {
            field_type: FieldType::Long,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: None,
            properties: None,
        }
    }

    /// 创建整型字段
    pub fn integer() -> Self {
        Self {
            field_type: FieldType::Integer,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: None,
            properties: None,
        }
    }

    /// 创建布尔字段
    pub fn boolean() -> Self {
        Self {
            field_type: FieldType::Boolean,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: None,
            properties: None,
        }
    }

    /// 创建日期字段
    pub fn date() -> Self {
        Self {
            field_type: FieldType::Date,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: None,
            properties: None,
        }
    }

    /// 创建日期字段（带格式）
    pub fn date_with_format(format: impl Into<String>) -> Self {
        Self {
            field_type: FieldType::Date,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: Some(format.into()),
            properties: None,
        }
    }

    /// 创建对象字段
    pub fn object(properties: Value) -> Self {
        Self {
            field_type: FieldType::Object,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: None,
            properties: Some(properties),
        }
    }

    /// 创建嵌套字段
    pub fn nested(properties: Value) -> Self {
        Self {
            field_type: FieldType::Nested,
            index: None,
            analyzer: None,
            search_analyzer: None,
            format: None,
            properties: Some(properties),
        }
    }

    /// 设置分析器
    pub fn with_analyzer(mut self, analyzer: impl Into<String>) -> Self {
        self.analyzer = Some(analyzer.into());
        self
    }

    /// 设置是否索引
    pub fn with_index(mut self, index: bool) -> Self {
        self.index = Some(index);
        self
    }
}

impl ElasticsearchClient {
    /// 创建索引
    ///
    /// # 参数
    /// - `index`: 索引名称
    /// - `settings`: 索引设置（可选）
    /// - `mappings`: 字段映射（可选）
    ///
    /// # 示例
    /// ```ignore
    /// let settings = IndexSettings::new()
    ///     .with_shards(3)
    ///     .with_replicas(1);
    ///
    /// let mappings = json!({
    ///     "properties": {
    ///         "title": { "type": "text" },
    ///         "created_at": { "type": "date" }
    ///     }
    /// });
    ///
    /// client.create_index("products", Some(settings), Some(mappings)).await?;
    /// ```
    pub async fn create_index(
        &self,
        index: &str,
        settings: Option<IndexSettings>,
        mappings: Option<Value>,
    ) -> AppResult<()> {
        info!("Creating index: {}", index);

        let mut body = json!({});

        if let Some(settings) = settings {
            body["settings"] = serde_json::to_value(settings)
                .map_err(|e| AppError::internal(format!("Failed to serialize settings: {}", e)))?;
        }

        if let Some(mappings) = mappings {
            body["mappings"] = mappings;
        }

        let response = self
            .inner()
            .indices()
            .create(IndicesCreateParts::Index(index))
            .body(body)
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to create index: {}", e)))?;

        if !response.status_code().is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::external_service(format!(
                "Create index failed: {}",
                body
            )));
        }

        info!("Index created successfully: {}", index);
        Ok(())
    }

    /// 删除索引
    pub async fn delete_index(&self, index: &str) -> AppResult<()> {
        info!("Deleting index: {}", index);

        let response = self
            .inner()
            .indices()
            .delete(IndicesDeleteParts::Index(&[index]))
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to delete index: {}", e)))?;

        if response.status_code().as_u16() == 404 {
            debug!("Index not found: {}", index);
            return Ok(());
        }

        if !response.status_code().is_success() {
            return Err(AppError::external_service(format!(
                "Delete index failed with status: {}",
                response.status_code()
            )));
        }

        info!("Index deleted successfully: {}", index);
        Ok(())
    }

    /// 检查索引是否存在
    pub async fn index_exists(&self, index: &str) -> AppResult<bool> {
        debug!("Checking if index exists: {}", index);

        let response = self
            .inner()
            .indices()
            .exists(IndicesExistsParts::Index(&[index]))
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to check index: {}", e)))?;

        Ok(response.status_code().is_success())
    }

    /// 获取索引映射
    pub async fn get_mapping(&self, index: &str) -> AppResult<Value> {
        debug!("Getting mapping for index: {}", index);

        let response = self
            .inner()
            .indices()
            .get_mapping(IndicesGetMappingParts::Index(&[index]))
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to get mapping: {}", e)))?;

        if !response.status_code().is_success() {
            return Err(AppError::external_service(format!(
                "Get mapping failed with status: {}",
                response.status_code()
            )));
        }

        let body: Value = response
            .json()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse response: {}", e)))?;

        Ok(body)
    }

    /// 更新索引映射
    ///
    /// 注意：只能添加新字段，不能修改已有字段的类型
    pub async fn put_mapping(&self, index: &str, mappings: Value) -> AppResult<()> {
        info!("Updating mapping for index: {}", index);

        let response = self
            .inner()
            .indices()
            .put_mapping(IndicesPutMappingParts::Index(&[index]))
            .body(mappings)
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to put mapping: {}", e)))?;

        if !response.status_code().is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::external_service(format!(
                "Put mapping failed: {}",
                body
            )));
        }

        info!("Mapping updated successfully for index: {}", index);
        Ok(())
    }

    /// 刷新索引
    ///
    /// 强制刷新索引，使最近的更改可搜索
    pub async fn refresh_index(&self, index: &str) -> AppResult<()> {
        debug!("Refreshing index: {}", index);

        let response = self
            .inner()
            .indices()
            .refresh(IndicesRefreshParts::Index(&[index]))
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to refresh index: {}", e)))?;

        if !response.status_code().is_success() {
            return Err(AppError::external_service(format!(
                "Refresh index failed with status: {}",
                response.status_code()
            )));
        }

        debug!("Index refreshed: {}", index);
        Ok(())
    }

    /// 创建索引（如果不存在）
    pub async fn create_index_if_not_exists(
        &self,
        index: &str,
        settings: Option<IndexSettings>,
        mappings: Option<Value>,
    ) -> AppResult<bool> {
        if self.index_exists(index).await? {
            debug!("Index already exists: {}", index);
            return Ok(false);
        }

        self.create_index(index, settings, mappings).await?;
        Ok(true)
    }
}
