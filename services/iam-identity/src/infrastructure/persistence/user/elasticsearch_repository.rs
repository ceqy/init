use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;
use tracing::instrument;

use crate::domain::user::User;
use adapter_elasticsearch::ElasticsearchClient;
use errors::AppResult;

/// 用户搜索文档
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSearchDocument {
    pub id: String,
    pub tenant_id: String,
    pub username: String,
    pub email: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&User> for UserSearchDocument {
    fn from(user: &User) -> Self {
        Self {
            id: user.id.0.to_string(),
            tenant_id: user.tenant_id.0.to_string(),
            username: user.username.as_str().to_string(),
            email: user.email.as_str().to_string(),
            status: user.status.to_string(),
            created_at: user.audit_info.created_at.to_rfc3339(),
            updated_at: user.audit_info.updated_at.to_rfc3339(),
        }
    }
}

/// Elasticsearch 用户仓库
pub struct ElasticsearchUserRepository {
    client: Arc<ElasticsearchClient>,
    index: String,
}

impl ElasticsearchUserRepository {
    pub fn new(client: Arc<ElasticsearchClient>, index: impl Into<String>) -> Self {
        Self {
            client,
            index: index.into(),
        }
    }

    /// 索引用户
    #[instrument(skip(self, user))]
    pub async fn index_user(&self, user: &User) -> AppResult<()> {
        let doc: UserSearchDocument = user.into();
        self.client.index(&self.index, &doc.id, &doc).await
    }

    /// 删除用户索引
    #[instrument(skip(self))]
    pub async fn delete_user(&self, user_id: &str) -> AppResult<()> {
        self.client.delete(&self.index, user_id).await?;
        Ok(())
    }

    /// 搜索用户
    #[instrument(skip(self))]
    pub async fn search_users(
        &self,
        query: &str,
        tenant_id: Option<&str>,
    ) -> AppResult<Vec<UserSearchDocument>> {
        let mut must_clauses = vec![];

        // 租户过滤
        if let Some(tid) = tenant_id {
            must_clauses.push(json!({ "term": { "tenant_id": tid } }));
        }

        // 关键词搜索 (username or email)
        if !query.is_empty() {
            must_clauses.push(json!({
                "multi_match": {
                    "query": query,
                    "fields": ["username", "email"],
                    "fuzziness": "AUTO"
                }
            }));
        }

        let search_query = json!({
            "query": {
                "bool": {
                    "must": must_clauses
                }
            }
        });

        self.client.search(&self.index, search_query).await
    }
}
