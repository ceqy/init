//! Elasticsearch 滚动查询（大数据分页）

use crate::client::ElasticsearchClient;
use elasticsearch::{ClearScrollParts, ScrollParts, SearchParts};
use errors::{AppError, AppResult};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use tracing::debug;

/// 滚动查询结果
#[derive(Debug)]
pub struct ScrollResult<T> {
    /// 当前批次的文档
    pub documents: Vec<T>,
    /// 滚动 ID（用于获取下一批）
    pub scroll_id: Option<String>,
    /// 总命中数
    pub total_hits: u64,
}

/// 滚动查询迭代器
pub struct ScrollIterator<'a, T> {
    client: &'a ElasticsearchClient,
    scroll_id: Option<String>,
    scroll_timeout: String,
    finished: bool,
    _marker: std::marker::PhantomData<T>,
}

impl<'a, T: DeserializeOwned> ScrollIterator<'a, T> {
    /// 获取下一批文档
    pub async fn next_batch(&mut self) -> AppResult<Option<Vec<T>>> {
        if self.finished {
            return Ok(None);
        }

        let scroll_id = match &self.scroll_id {
            Some(id) => id.clone(),
            None => {
                self.finished = true;
                return Ok(None);
            }
        };

        let result = self
            .client
            .scroll_next::<T>(&scroll_id, &self.scroll_timeout)
            .await?;

        if result.documents.is_empty() {
            self.finished = true;
            // 清理滚动上下文
            if let Some(id) = &self.scroll_id {
                let _ = self.client.clear_scroll(id).await;
            }
            return Ok(None);
        }

        self.scroll_id = result.scroll_id;
        Ok(Some(result.documents))
    }

    /// 清理滚动上下文
    pub async fn close(self) -> AppResult<()> {
        if let Some(id) = &self.scroll_id {
            self.client.clear_scroll(id).await?;
        }
        Ok(())
    }
}

impl ElasticsearchClient {
    /// 开始滚动查询
    ///
    /// 用于处理大量数据的分页查询，避免深度分页问题
    ///
    /// # 参数
    /// - `index`: 索引名称
    /// - `query`: 查询条件
    /// - `size`: 每批返回的文档数量
    /// - `scroll_timeout`: 滚动上下文保持时间（如 "1m", "5m"）
    ///
    /// # 示例
    /// ```ignore
    /// let result = client.scroll_search::<Product>(
    ///     "products",
    ///     json!({ "query": { "match_all": {} } }),
    ///     1000,
    ///     "1m",
    /// ).await?;
    ///
    /// // 处理第一批
    /// for doc in result.documents {
    ///     // ...
    /// }
    ///
    /// // 获取后续批次
    /// if let Some(scroll_id) = result.scroll_id {
    ///     let next = client.scroll_next::<Product>(&scroll_id, "1m").await?;
    /// }
    /// ```
    pub async fn scroll_search<T: DeserializeOwned>(
        &self,
        index: &str,
        query: Value,
        size: usize,
        scroll_timeout: &str,
    ) -> AppResult<ScrollResult<T>> {
        debug!(
            "Starting scroll search on index: {}, size: {}",
            index, size
        );

        let response = self
            .inner()
            .search(SearchParts::Index(&[index]))
            .scroll(scroll_timeout)
            .size(size as i64)
            .body(query)
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Scroll search failed: {}", e)))?;

        if !response.status_code().is_success() {
            return Err(AppError::external_service(format!(
                "Scroll search failed with status: {}",
                response.status_code()
            )));
        }

        let body: Value = response
            .json()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse response: {}", e)))?;

        self.parse_scroll_response(body)
    }

    /// 获取下一批滚动结果
    pub async fn scroll_next<T: DeserializeOwned>(
        &self,
        scroll_id: &str,
        scroll_timeout: &str,
    ) -> AppResult<ScrollResult<T>> {
        debug!("Fetching next scroll batch");

        let response = self
            .inner()
            .scroll(ScrollParts::None)
            .body(json!({
                "scroll": scroll_timeout,
                "scroll_id": scroll_id
            }))
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Scroll next failed: {}", e)))?;

        if !response.status_code().is_success() {
            return Err(AppError::external_service(format!(
                "Scroll next failed with status: {}",
                response.status_code()
            )));
        }

        let body: Value = response
            .json()
            .await
            .map_err(|e| AppError::external_service(format!("Failed to parse response: {}", e)))?;

        self.parse_scroll_response(body)
    }

    /// 清理滚动上下文
    pub async fn clear_scroll(&self, scroll_id: &str) -> AppResult<()> {
        debug!("Clearing scroll context");

        let response = self
            .inner()
            .clear_scroll(ClearScrollParts::None)
            .body(json!({ "scroll_id": [scroll_id] }))
            .send()
            .await
            .map_err(|e| AppError::external_service(format!("Clear scroll failed: {}", e)))?;

        if !response.status_code().is_success() {
            return Err(AppError::external_service(format!(
                "Clear scroll failed with status: {}",
                response.status_code()
            )));
        }

        debug!("Scroll context cleared");
        Ok(())
    }

    /// 创建滚动迭代器
    ///
    /// 便捷方法，用于迭代处理大量数据
    ///
    /// # 示例
    /// ```ignore
    /// let mut iter = client.scroll_iter::<Product>(
    ///     "products",
    ///     json!({ "query": { "match_all": {} } }),
    ///     1000,
    ///     "1m",
    /// ).await?;
    ///
    /// while let Some(batch) = iter.next_batch().await? {
    ///     for doc in batch {
    ///         // 处理文档
    ///     }
    /// }
    ///
    /// iter.close().await?;
    /// ```
    pub async fn scroll_iter<'a, T: DeserializeOwned>(
        &'a self,
        index: &str,
        query: Value,
        size: usize,
        scroll_timeout: &str,
    ) -> AppResult<(Vec<T>, ScrollIterator<'a, T>)> {
        let result = self
            .scroll_search::<T>(index, query, size, scroll_timeout)
            .await?;

        let iter = ScrollIterator {
            client: self,
            scroll_id: result.scroll_id,
            scroll_timeout: scroll_timeout.to_string(),
            finished: false,
            _marker: std::marker::PhantomData,
        };

        Ok((result.documents, iter))
    }

    /// 解析滚动响应
    fn parse_scroll_response<T: DeserializeOwned>(
        &self,
        body: Value,
    ) -> AppResult<ScrollResult<T>> {
        let scroll_id = body["_scroll_id"].as_str().map(|s| s.to_string());

        let total_hits = body["hits"]["total"]["value"].as_u64().unwrap_or(0);

        let hits = body["hits"]["hits"]
            .as_array()
            .ok_or_else(|| AppError::external_service("Invalid scroll response"))?;

        let mut documents = Vec::with_capacity(hits.len());
        for hit in hits {
            if let Some(source) = hit.get("_source") {
                let doc: T = serde_json::from_value(source.clone()).map_err(|e| {
                    AppError::external_service(format!("Failed to deserialize document: {}", e))
                })?;
                documents.push(doc);
            }
        }

        debug!(
            "Scroll batch: {} documents, total: {}",
            documents.len(),
            total_hits
        );

        Ok(ScrollResult {
            documents,
            scroll_id,
            total_hits,
        })
    }
}
