use super::domain_event::IamAccessDomainEvent;
use super::publisher::DomainEventPublisher;
use async_trait::async_trait;
use errors::AppResult;
use std::sync::Arc;

/// 广播事件发布器
/// 将事件分发给所有注册的发布器
pub struct BroadcastEventPublisher {
    publishers: Vec<Arc<dyn DomainEventPublisher>>,
}

impl BroadcastEventPublisher {
    pub fn new(publishers: Vec<Arc<dyn DomainEventPublisher>>) -> Self {
        Self { publishers }
    }
}

#[async_trait]
impl DomainEventPublisher for BroadcastEventPublisher {
    async fn publish(&self, event: &IamAccessDomainEvent) -> AppResult<()> {
        for publisher in &self.publishers {
            if let Err(e) = publisher.publish(event).await {
                // 记录错误但不中断广播
                tracing::error!("Failed to publish event to one of the publishers: {}", e);
            }
        }
        Ok(())
    }
}
