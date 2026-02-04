//! Kafka 事件发布器

use adapter_kafka::{KafkaEventPublisher as InnerPublisher, KafkaProducerConfig};
use async_trait::async_trait;
use errors::{AppError, AppResult};
use ports::EventPublisher;
use serde::Serialize;

/// Kafka 事件发布器 (封装 adapter-kafka)
pub struct KafkaEventPublisher {
    inner: InnerPublisher,
}

impl KafkaEventPublisher {
    /// 创建新的 Kafka 事件发布器
    pub fn new(config: &config::KafkaConfig) -> Result<Self, AppError> {
        let producer_config =
            KafkaProducerConfig::new(&config.bootstrap_servers).with_client_id("iam-access");

        let inner = InnerPublisher::new(&producer_config)?;

        Ok(Self { inner })
    }
}

#[async_trait]
impl EventPublisher for KafkaEventPublisher {
    async fn publish<E: Serialize + Send + Sync>(&self, topic: &str, event: &E) -> AppResult<()> {
        self.inner.publish(topic, event).await
    }

    async fn publish_raw(&self, topic: &str, payload: &str) -> AppResult<()> {
        self.inner.publish_raw(topic, payload).await
    }

    async fn publish_batch<E: Serialize + Send + Sync>(
        &self,
        topic: &str,
        events: &[E],
    ) -> AppResult<()> {
        self.inner.publish_batch(topic, events).await
    }
}
