use super::outbox_repository::{OutboxEvent, OutboxRepository};
use crate::infrastructure::events::domain_event::IamAccessDomainEvent;
use crate::infrastructure::events::publisher::DomainEventPublisher;
use errors::AppResult;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::interval;
use tracing::{debug, error, info};

/// Outbox 处理器配置
#[derive(Debug, Clone)]
pub struct OutboxProcessorConfig {
    /// 扫描间隔
    pub scan_interval: Duration,
    /// 每批处理的消息数量
    pub batch_size: i64,
    /// 清理已处理消息的保留时间
    pub retention_period: Duration,
}

impl Default for OutboxProcessorConfig {
    fn default() -> Self {
        Self {
            scan_interval: Duration::from_secs(5),
            batch_size: 100,
            retention_period: Duration::from_secs(86400 * 7), // 7 天
        }
    }
}

/// Outbox 处理器
/// 替代原有的 OutboxPublisher，支持强类型事件广播
pub struct OutboxProcessor {
    outbox_repo: Arc<dyn OutboxRepository>,
    publisher: Arc<dyn DomainEventPublisher>,
    config: OutboxProcessorConfig,
}

impl OutboxProcessor {
    pub fn new(
        outbox_repo: Arc<dyn OutboxRepository>,
        publisher: Arc<dyn DomainEventPublisher>,
        config: OutboxProcessorConfig,
    ) -> Self {
        Self {
            outbox_repo,
            publisher,
            config,
        }
    }

    /// 启动后台处理任务
    pub fn start(self: Arc<Self>) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            info!("Outbox processor started");
            let mut scan_ticker = interval(self.config.scan_interval);
            let mut cleanup_ticker = interval(Duration::from_secs(3600));

            loop {
                tokio::select! {
                    _ = scan_ticker.tick() => {
                        if let Err(e) = self.process_pending_messages().await {
                            error!("Failed to process pending messages: {}", e);
                        }
                    }
                    _ = cleanup_ticker.tick() => {
                        if let Err(e) = self.cleanup_processed_messages().await {
                            error!("Failed to cleanup processed messages: {}", e);
                        }
                    }
                }
            }
        })
    }

    /// 处理待处理的消息
    async fn process_pending_messages(&self) -> AppResult<()> {
        let events = self.outbox_repo.get_pending(self.config.batch_size).await?;

        if events.is_empty() {
            return Ok(());
        }

        debug!("Processing {} pending outbox messages", events.len());

        for event in events {
            match self.process_event(&event).await {
                Ok(_) => {
                    if let Err(e) = self.outbox_repo.mark_published(event.id).await {
                        error!("Failed to mark event {} as published: {}", event.id, e);
                    }
                }
                Err(e) => {
                    error!("Failed to process event {}: {}", event.id, e);
                    if let Err(mark_err) =
                        self.outbox_repo.mark_failed(event.id, &e.to_string()).await
                    {
                        error!("Failed to mark event {} as failed: {}", event.id, mark_err);
                    }
                }
            }
        }

        Ok(())
    }

    async fn process_event(&self, record: &OutboxEvent) -> AppResult<()> {
        // 反序列化事件
        // 注意：这里我们假设 payload 是 IamAccessDomainEvent 的 JSON 表示
        // 但之前写入的是 PolicyEvent 等的具体 JSON。
        // 我们需要由 Record 中的 aggregate_type/event_type 来决定反序列化成哪个 Variant
        // 或者，我们应该在写入时就包装成 IamAccessDomainEvent

        // 检查之前的写入逻辑：
        // handlers.rs:
        // let event = PolicyEvent::created(...);
        // let payload = serde_json::to_string(&event)?;
        // uow.save_outbox_event(..., &payload)

        // 所以 payload 是具体事件的 JSON。
        // 我们需要根据 aggregate_type 和 event_type 还原出 IamAccessDomainEvent。
        // 或者，更简单的方法是：修改 handlers.rs 写入时使用 IamAccessDomainEvent。

        // 考虑到迁移成本，我们可以在这里做适配。
        let domain_event = if record.aggregate_type == "Policy" {
            let policy_event: crate::domain::policy::events::PolicyEvent =
                serde_json::from_str(&record.payload).map_err(|e| {
                    errors::AppError::internal(format!("Failed to deserialize PolicyEvent: {}", e))
                })?;
            IamAccessDomainEvent::Policy(policy_event)
        } else if record.aggregate_type == "Role" || record.aggregate_type == "User" {
            // RbacEvent 覆盖 Role 和 UserRole
            let rbac_event: crate::domain::role::events::RbacEvent =
                serde_json::from_str(&record.payload).map_err(|e| {
                    errors::AppError::internal(format!("Failed to deserialize RbacEvent: {}", e))
                })?;
            IamAccessDomainEvent::Rbac(rbac_event)
        } else {
            return Err(errors::AppError::internal(format!(
                "Unknown aggregate type: {}",
                record.aggregate_type
            )));
        };

        self.publisher.publish(&domain_event).await
    }

    async fn cleanup_processed_messages(&self) -> AppResult<()> {
        let before = chrono::Utc::now()
            - chrono::Duration::from_std(self.config.retention_period).map_err(|e| {
                errors::AppError::internal(format!("Invalid retention period: {}", e))
            })?;

        let deleted = self.outbox_repo.delete_published(before).await?;
        if deleted > 0 {
            info!("Cleaned up {} processed outbox messages", deleted);
        }
        Ok(())
    }
}
