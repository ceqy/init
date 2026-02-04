use super::event_publisher::{EventPublisher, IamDomainEvent};
use adapter_clickhouse::ClickHouseBusinessEventRepository;
use async_trait::async_trait;
use ports::{BusinessEvent, BusinessEventRepository};
use std::sync::Arc;

/// ClickHouse 事件处理器
///
/// 负责将领域事件异步写入 ClickHouse 进行分析
pub struct ClickHouseEventHandler {
    repository: Arc<ClickHouseBusinessEventRepository>,
}

impl ClickHouseEventHandler {
    pub fn new(repository: Arc<ClickHouseBusinessEventRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl EventPublisher for ClickHouseEventHandler {
    async fn publish(&self, event: IamDomainEvent) {
        let payload = match serde_json::to_string(&event) {
            Ok(p) => p,
            Err(e) => {
                tracing::error!(error = %e, "Failed to serialize event");
                return;
            }
        };

        // 版本号暂时硬编码为 1，未来可以从 metadata 中提取或由 event 提供
        let business_event = BusinessEvent::new(
            event.tenant_id().0,
            event.event_type(),
            event.aggregate_type(),
            event.aggregate_id(),
            1,
            payload,
        );

        if let Err(e) = self.repository.record(business_event).await {
            tracing::error!(
                error = %e,
                event_type = event.event_type(),
                "Failed to persist event to ClickHouse"
            );
        }
    }

    async fn publish_all(&self, events: Vec<IamDomainEvent>) {
        let business_events: Vec<BusinessEvent> = events
            .into_iter()
            .filter_map(|event| {
                let payload = match serde_json::to_string(&event) {
                    Ok(p) => p,
                    Err(e) => {
                        tracing::error!(error = %e, "Failed to serialize event");
                        return None;
                    }
                };

                Some(BusinessEvent::new(
                    event.tenant_id().0,
                    event.event_type(),
                    event.aggregate_type(),
                    event.aggregate_id(),
                    1,
                    payload,
                ))
            })
            .collect();

        if business_events.is_empty() {
            return;
        }

        if let Err(e) = self.repository.record_batch(business_events).await {
            tracing::error!(error = %e, "Failed to persist batch events to ClickHouse");
        }
    }
}
