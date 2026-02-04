//! Elasticsearch 客户端

use crate::config::ElasticsearchConfig;
use elasticsearch::{
    auth::Credentials,
    cert::CertificateValidation,
    http::transport::{SingleNodeConnectionPool, TransportBuilder},
    Elasticsearch, IndexParts, SearchParts, GetParts, DeleteParts,
};
use errors::{AppError, AppResult};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use tracing::{debug, info};
use url::Url;

/// Elasticsearch 客户端
pub struct ElasticsearchClient {
    client: Elasticsearch,
    config: ElasticsearchConfig,
}

impl ElasticsearchClient {
    /// 创建新的 Elasticsearch 客户端
    pub async fn new(config: ElasticsearchConfig) -> AppResult<Self> {
        let url = Url::parse(&config.url)
            .map_err(|e| AppError::internal(format!("Invalid URL: {}", e)))?;

        let conn_pool = SingleNodeConnectionPool::new(url);
        let credentials = Credentials::Basic(config.username.clone(), config.password.clone());

        let cert_validation = if config.verify_ssl {
            CertificateValidation::Default
        } else {
            CertificateValidation::None
        };

        let transport = TransportBuilder::new(conn_pool)
            .auth(credentials)
            .cert_validation(cert_validation)
            .build()
            .map_err(|e| AppError::internal(format!("Failed to build transport: {}", e)))?;

        let client = Elasticsearch::new(transport);

        info!("Elasticsearch client created for: {}", config.url);

        Ok(Self { client, config })
    }

    /// 索引文档
    pub async fn index<T: Serialize>(
        &self,
        index: &str,
        id: &str,
        document: &T,
    ) -> AppResult<()> {
        debug!("Indexing document: {}/{}", index, id);

        let response = self
            .client
            .index(IndexParts::IndexId(index, id))
            .body(document)
            .send()
            .await
            .map_err(|e| AppError::internal(format!("Failed to index document: {}", e)))?;

        if !response.status_code().is_success() {
            return Err(AppError::internal(format!(
                "Index failed with status: {}",
                response.status_code()
            )));
        }

        debug!("Document indexed successfully: {}/{}", index, id);
        Ok(())
    }

    /// 获取文档
    pub async fn get<T: DeserializeOwned>(&self, index: &str, id: &str) -> AppResult<Option<T>> {
        debug!("Getting document: {}/{}", index, id);

        let response = self
            .client
            .get(GetParts::IndexId(index, id))
            .send()
            .await
            .map_err(|e| AppError::internal(format!("Failed to get document: {}", e)))?;

        if response.status_code().as_u16() == 404 {
            return Ok(None);
        }

        if !response.status_code().is_success() {
            return Err(AppError::internal(format!(
                "Get failed with status: {}",
                response.status_code()
            )));
        }

        let body: Value = response
            .json()
            .await
            .map_err(|e| AppError::internal(format!("Failed to parse response: {}", e)))?;

        let source = body
            .get("_source")
            .ok_or_else(|| AppError::internal("No _source in response"))?;

        let doc: T = serde_json::from_value(source.clone())
            .map_err(|e| AppError::internal(format!("Failed to deserialize document: {}", e)))?;

        Ok(Some(doc))
    }

    /// 删除文档
    pub async fn delete(&self, index: &str, id: &str) -> AppResult<bool> {
        debug!("Deleting document: {}/{}", index, id);

        let response = self
            .client
            .delete(DeleteParts::IndexId(index, id))
            .send()
            .await
            .map_err(|e| AppError::internal(format!("Failed to delete document: {}", e)))?;

        if response.status_code().as_u16() == 404 {
            return Ok(false);
        }

        if !response.status_code().is_success() {
            return Err(AppError::internal(format!(
                "Delete failed with status: {}",
                response.status_code()
            )));
        }

        debug!("Document deleted successfully: {}/{}", index, id);
        Ok(true)
    }

    /// 搜索文档
    pub async fn search<T: DeserializeOwned>(
        &self,
        index: &str,
        query: Value,
    ) -> AppResult<Vec<T>> {
        debug!("Searching in index: {}", index);

        let response = self
            .client
            .search(SearchParts::Index(&[index]))
            .body(query)
            .send()
            .await
            .map_err(|e| AppError::internal(format!("Failed to search: {}", e)))?;

        if !response.status_code().is_success() {
            return Err(AppError::internal(format!(
                "Search failed with status: {}",
                response.status_code()
            )));
        }

        let body: Value = response
            .json()
            .await
            .map_err(|e| AppError::internal(format!("Failed to parse response: {}", e)))?;

        let hits = body
            .get("hits")
            .and_then(|h| h.get("hits"))
            .and_then(|h| h.as_array())
            .ok_or_else(|| AppError::internal("Invalid search response"))?;

        let mut results = Vec::new();
        for hit in hits {
            if let Some(source) = hit.get("_source") {
                let doc: T = serde_json::from_value(source.clone())
                    .map_err(|e| AppError::internal(format!("Failed to deserialize: {}", e)))?;
                results.push(doc);
            }
        }

        debug!("Search returned {} results", results.len());
        Ok(results)
    }

    /// 简单查询搜索
    pub async fn simple_search<T: DeserializeOwned>(
        &self,
        index: &str,
        field: &str,
        value: &str,
    ) -> AppResult<Vec<T>> {
        let query = json!({
            "query": {
                "match": {
                    field: value
                }
            }
        });
        self.search(index, query).await
    }

    /// 获取底层客户端
    pub fn inner(&self) -> &Elasticsearch {
        &self.client
    }

    /// 获取配置
    pub fn config(&self) -> &ElasticsearchConfig {
        &self.config
    }
}
