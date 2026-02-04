use super::domain_event::IamAccessDomainEvent;
use super::kafka_event_publisher::KafkaEventPublisher;
use super::publisher::DomainEventPublisher;
use async_trait::async_trait;
use errors::AppResult;
use ports::EventPublisher; // Import trait to use its methods
use std::sync::Arc;

/// Kafka 领域事件发布适配器
/// 将 IamAccessDomainEvent 转换为 Topic 并发布到 Kafka
pub struct KafkaDomainEventPublisherAdapter {
    inner: Arc<KafkaEventPublisher>,
}

impl KafkaDomainEventPublisherAdapter {
    pub fn new(inner: Arc<KafkaEventPublisher>) -> Self {
        Self { inner }
    }
}

#[async_trait]
impl DomainEventPublisher for KafkaDomainEventPublisherAdapter {
    async fn publish(&self, event: &IamAccessDomainEvent) -> AppResult<()> {
        let topic = format!(
            "rbac.{}.{}",
            event.aggregate_type().to_lowercase(),
            event.event_type().to_lowercase()
        );
        self.inner.publish(&topic, event).await
    }
}
