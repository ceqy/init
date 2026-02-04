use super::domain_event::IamAccessDomainEvent;
use super::publisher::DomainEventPublisher;
use adapter_clickhouse::ClickHouseBusinessEventRepository;
use async_trait::async_trait;
use errors::AppResult;
use ports::BusinessEvent;
use ports::BusinessEventRepository;
use std::sync::Arc;

/// ClickHouse 事件处理器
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
impl DomainEventPublisher for ClickHouseEventHandler {
    async fn publish(&self, event: &IamAccessDomainEvent) -> AppResult<()> {
        let payload = match serde_json::to_string(event) {
            Ok(p) => p,
            Err(e) => {
                tracing::error!("Failed to serialize event: {}", e);
                return Ok(()); // 忽略序列化错误，不影响主流程
            }
        };

        // 从此处的 domain event 中提取通用 BusinessEvent 字段
        let business_event = BusinessEvent::new(
            // 这里我们需要 parse tenant_id，但 Outbox Event 已经是 String，
            // 且 IamAccessDomainEvent::tenant_id() 返回 String
            // BusinessEvent 需要 Uuid.
            // 我们尝试 parse，如果失败则用 default (虽然不太可能)
            uuid::Uuid::parse_str(&event.tenant_id()).unwrap_or_default(),
            event.event_type(),
            event.aggregate_type(),
            event.aggregate_id(),
            1, // Event version
            payload,
        );

        if let Err(e) = self.repository.record(business_event).await {
            tracing::error!(
                error = %e,
                event_type = event.event_type(),
                "Failed to persist event to ClickHouse"
            );
        }

        Ok(())
    }
}
