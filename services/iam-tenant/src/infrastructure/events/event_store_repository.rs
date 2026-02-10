//! 事件存储仓库
//!
//! 提供事件查询功能（审计用）

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// 存储的领域事件
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct StoredEvent {
    pub id: Uuid,
    pub event_type: String,
    pub aggregate_type: String,
    pub aggregate_id: String,
    pub tenant_id: Uuid,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// 事件查询参数
#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct EventQuery {
    pub tenant_id: Option<Uuid>,
    pub event_type: Option<String>,
    pub aggregate_type: Option<String>,
    pub aggregate_id: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

/// 事件存储仓库 trait
#[allow(dead_code)]
#[async_trait]
pub trait EventStoreRepository: Send + Sync {
    /// 查询事件
    async fn find_events(&self, query: EventQuery) -> Result<Vec<StoredEvent>, sqlx::Error>;

    /// 获取聚合的审计历史
    async fn find_by_aggregate_id(
        &self,
        aggregate_id: &str,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<StoredEvent>, sqlx::Error>;

    /// 获取事件总数
    async fn count_events(&self, query: &EventQuery) -> Result<i64, sqlx::Error>;
}

/// PostgreSQL 事件存储仓库实现
#[allow(dead_code)]
pub struct PostgresEventStoreRepository {
    pool: PgPool,
}

impl PostgresEventStoreRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl EventStoreRepository for PostgresEventStoreRepository {
    async fn find_events(&self, query: EventQuery) -> Result<Vec<StoredEvent>, sqlx::Error> {
        let events = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                String,
                String,
                Uuid,
                serde_json::Value,
                DateTime<Utc>,
            ),
        >(
            r#"
            SELECT id, event_type, aggregate_type, aggregate_id, tenant_id, payload, created_at
            FROM domain_events
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(query.limit)
        .bind(query.offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(events
            .into_iter()
            .map(
                |(id, event_type, aggregate_type, aggregate_id, tenant_id, payload, created_at)| {
                    StoredEvent {
                        id,
                        event_type,
                        aggregate_type,
                        aggregate_id,
                        tenant_id,
                        payload,
                        created_at,
                    }
                },
            )
            .collect())
    }

    async fn find_by_aggregate_id(
        &self,
        aggregate_id: &str,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<StoredEvent>, sqlx::Error> {
        let events = sqlx::query_as::<
            _,
            (
                Uuid,
                String,
                String,
                String,
                Uuid,
                serde_json::Value,
                DateTime<Utc>,
            ),
        >(
            r#"
            SELECT id, event_type, aggregate_type, aggregate_id, tenant_id, payload, created_at
            FROM domain_events
            WHERE aggregate_id = $1 AND tenant_id = $2
            ORDER BY created_at DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(aggregate_id)
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(events
            .into_iter()
            .map(
                |(id, event_type, aggregate_type, aggregate_id, tenant_id, payload, created_at)| {
                    StoredEvent {
                        id,
                        event_type,
                        aggregate_type,
                        aggregate_id,
                        tenant_id,
                        payload,
                        created_at,
                    }
                },
            )
            .collect())
    }

    async fn count_events(&self, _query: &EventQuery) -> Result<i64, sqlx::Error> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM domain_events")
            .fetch_one(&self.pool)
            .await?;
        Ok(count.0)
    }
}
