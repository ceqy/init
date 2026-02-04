//! Elasticsearch 批量操作

use crate::client::ElasticsearchClient;
use elasticsearch::http::request::JsonBody;
use elasticsearch::BulkParts;
use errors::{AppError, AppResult};
use serde::Serialize;
use serde_json::{json, Value};
use tracing::debug;

/// 批量操作类型
#[derive(Debug, Clone)]
pub enum BulkAction<T: Serialize> {
    /// 索引文档（创建或更新）
    Index {
        index: String,
        id: Option<String>,
        document: T,
    },
    /// 创建文档（如果存在则失败）
    Create {
        index: String,
        id: String,
        document: T,
    },
    /// 更新文档
    Update {
        index: String,
        id: String,
        document: T,
    },
    /// 删除文档
    Delete { index: String, id: String },
}

/// 批量操作结果
#[derive(Debug, Clone)]
pub struct BulkResult {
    /// 操作耗时（毫秒）
    pub took: u64,
    /// 是否有错误
    pub errors: bool,
    /// 成功数量
    pub success_count: usize,
    /// 失败数量
    pub failed_count: usize,
    /// 失败项详情
    pub failed_items: Vec<BulkFailedItem>,
}

/// 批量操作失败项
#[derive(Debug, Clone)]
pub struct BulkFailedItem {
    /// 操作索引位置
    pub index: usize,
    /// 错误类型
    pub error_type: String,
    /// 错误原因
    pub reason: String,
}

impl ElasticsearchClient {
    /// 执行批量操作
    ///
    /// # 示例
    /// ```ignore
    /// let actions = vec![
    ///     BulkAction::Index {
    ///         index: "products".to_string(),
    ///         id: Some("1".to_string()),
    ///         document: product1,
    ///     },
    ///     BulkAction::Delete {
    ///         index: "products".to_string(),
    ///         id: "2".to_string(),
    ///     },
    /// ];
    /// let result = client.bulk(actions).await?;
    /// ```
    pub async fn bulk<T: Serialize>(&self, actions: Vec<BulkAction<T>>) -> AppResult<BulkResult> {
        if actions.is_empty() {
            return Ok(BulkResult {
                took: 0,
                errors: false,
                success_count: 0,
                failed_count: 0,
                failed_items: vec![],
            });
        }

        debug!("Executing bulk operation with {} actions", actions.len());

        let mut body: Vec<JsonBody<Value>> = Vec::with_capacity(actions.len() * 2);

        for action in &actions {
            match action {
                BulkAction::Index {
                    index,
                    id,
                    document,
                } => {
                    let mut meta = json!({ "index": { "_index": index } });
                    if let Some(id) = id {
                        meta["index"]["_id"] = json!(id);
                    }
                    body.push(JsonBody::new(meta));
                    let doc_value = serde_json::to_value(document).map_err(|e| {
                        AppError::internal(format!("Failed to serialize document: {}", e))
                    })?;
                    body.push(JsonBody::new(doc_value));
                }
                BulkAction::Create {
                    index,
                    id,
                    document,
                } => {
                    body.push(JsonBody::new(
                        json!({ "create": { "_index": index, "_id": id } }),
                    ));
                    let doc_value = serde_json::to_value(document).map_err(|e| {
                        AppError::internal(format!("Failed to serialize document: {}", e))
                    })?;
                    body.push(JsonBody::new(doc_value));
                }
                BulkAction::Update {
                    index,
                    id,
                    document,
                } => {
                    body.push(JsonBody::new(
                        json!({ "update": { "_index": index, "_id": id } }),
                    ));
                    body.push(JsonBody::new(json!({ "doc": document })));
                }
                BulkAction::Delete { index, id } => {
                    body.push(JsonBody::new(
                        json!({ "delete": { "_index": index, "_id": id } }),
                    ));
                }
            }
        }

        let response = self
            .inner()
            .bulk(BulkParts::None)
            .body(body)
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Bulk operation failed: {}", e)))?;

        if !response.status_code().is_success() {
            return Err(AppError::external_service(format!(
                "Bulk operation failed with status: {}",
                response.status_code()
            )));
        }

        let result: Value = response
            .json()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse response: {}", e)))?;

        let took = result["took"].as_u64().unwrap_or(0);
        let errors = result["errors"].as_bool().unwrap_or(false);

        let mut success_count = 0;
        let mut failed_count = 0;
        let mut failed_items = Vec::new();

        if let Some(items) = result["items"].as_array() {
            for (idx, item) in items.iter().enumerate() {
                let action_result = item
                    .as_object()
                    .and_then(|o| o.values().next())
                    .and_then(|v| v.as_object());

                if let Some(action_result) = action_result {
                    if action_result.contains_key("error") {
                        failed_count += 1;
                        let error = &action_result["error"];
                        failed_items.push(BulkFailedItem {
                            index: idx,
                            error_type: error["type"].as_str().unwrap_or("unknown").to_string(),
                            reason: error["reason"].as_str().unwrap_or("unknown").to_string(),
                        });
                    } else {
                        success_count += 1;
                    }
                }
            }
        }

        debug!(
            "Bulk operation completed: {} success, {} failed",
            success_count, failed_count
        );

        Ok(BulkResult {
            took,
            errors,
            success_count,
            failed_count,
            failed_items,
        })
    }

    /// 批量索引文档
    ///
    /// 便捷方法，用于批量索引同一索引的多个文档
    pub async fn bulk_index<T: Serialize>(
        &self,
        index: &str,
        documents: Vec<(String, T)>,
    ) -> AppResult<BulkResult> {
        let actions: Vec<BulkAction<T>> = documents
            .into_iter()
            .map(|(id, doc)| BulkAction::Index {
                index: index.to_string(),
                id: Some(id),
                document: doc,
            })
            .collect();

        self.bulk(actions).await
    }

    /// 批量删除文档
    ///
    /// 便捷方法，用于批量删除同一索引的多个文档
    pub async fn bulk_delete(&self, index: &str, ids: Vec<String>) -> AppResult<BulkResult> {
        let actions: Vec<BulkAction<()>> = ids
            .into_iter()
            .map(|id| BulkAction::Delete {
                index: index.to_string(),
                id,
            })
            .collect();

        self.bulk(actions).await
    }

    /// 批量更新文档
    ///
    /// 便捷方法，用于批量更新同一索引的多个文档
    pub async fn bulk_update<T: Serialize>(
        &self,
        index: &str,
        documents: Vec<(String, T)>,
    ) -> AppResult<BulkResult> {
        let actions: Vec<BulkAction<T>> = documents
            .into_iter()
            .map(|(id, doc)| BulkAction::Update {
                index: index.to_string(),
                id,
                document: doc,
            })
            .collect();

        self.bulk(actions).await
    }
}
