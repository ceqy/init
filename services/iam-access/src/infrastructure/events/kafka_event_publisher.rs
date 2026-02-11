//! Kafka 事件发布器

use adapter_kafka::{KafkaEventPublisher as InnerPublisher, ProducerConfig, SaslConfig};
use async_trait::async_trait;
use errors::{AppError, AppResult};
use ports::EventPublisher;
use secrecy::ExposeSecret;
use serde::Serialize;

/// Kafka 事件发布器 (封装 adapter-kafka)
pub struct KafkaEventPublisher {
    inner: InnerPublisher,
}

impl KafkaEventPublisher {
    /// 创建新的 Kafka 事件发布器
    pub fn new(config: &config::KafkaConfig) -> Result<Self, AppError> {
        let mut producer_config =
            ProducerConfig::new(&config.bootstrap_servers).with_client_id("iam-access");

        // 配置 SASL 认证
        if let (Some(username), Some(password)) = (&config.username, &config.password) {
            let sasl = SaslConfig::plain(username, password.expose_secret());
            producer_config = producer_config.with_sasl(sasl);
        }

        let inner = InnerPublisher::from_producer_config(&producer_config)?;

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
