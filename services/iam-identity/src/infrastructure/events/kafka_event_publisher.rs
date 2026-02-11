//! Kafka 事件发布器
//!
//! 特性：
//! - 支持重试机制
//! - 高吞吐量
//! - 持久化消息

use crate::infrastructure::events::{EventPublisher, IamDomainEvent};
use adapter_kafka::{KafkaEventPublisher as InnerPublisher, ProducerConfig, SaslConfig};
use async_trait::async_trait;
use secrecy::ExposeSecret;
use std::time::Duration;
use tracing::{debug, error, warn};

/// Kafka 事件发布器
pub struct KafkaEventPublisher {
    inner: InnerPublisher,
    topic: String,
    max_retries: u32,
    retry_delay: Duration,
}

impl KafkaEventPublisher {
    /// 创建新的 Kafka 事件发布器
    pub fn new(config: &config::KafkaConfig, topic: &str) -> Result<Self, errors::AppError> {
        let mut producer_config =
            ProducerConfig::new(&config.bootstrap_servers).with_client_id("iam-identity");

        // 配置 SASL 认证
        if let (Some(username), Some(password)) = (&config.username, &config.password) {
            let sasl = SaslConfig::plain(username, password.expose_secret());
            producer_config = producer_config.with_sasl(sasl);
        }

        let inner = InnerPublisher::from_producer_config(&producer_config)?;

        Ok(Self {
            inner,
            topic: topic.to_string(),
            max_retries: 3,
            retry_delay: Duration::from_millis(100),
        })
    }

    /// 设置最大重试次数
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// 设置重试延迟
    pub fn with_retry_delay(mut self, delay: Duration) -> Self {
        self.retry_delay = delay;
        self
    }

    /// 带重试的发布
    async fn publish_with_retry(
        &self,
        key: String,
        payload: String,
    ) -> Result<(), errors::AppError> {
        let mut last_error = None;

        for attempt in 0..=self.max_retries {
            if attempt > 0 {
                tokio::time::sleep(self.retry_delay * attempt).await;
            }

            match self
                .inner
                .publish_with_key(&self.topic, &key, &payload)
                .await
            {
                Ok(_) => return Ok(()),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < self.max_retries {
                        warn!(
                            attempt = attempt + 1,
                            max_retries = self.max_retries,
                            "Kafka publish failed, retrying..."
                        );
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            errors::AppError::internal("Failed to publish event to Kafka after retries")
        }))
    }
}

#[async_trait]
impl EventPublisher for KafkaEventPublisher {
    async fn publish(&self, event: IamDomainEvent) {
        let event_type = event.event_type();
        let partition_key = event.aggregate_id();

        let payload = match serde_json::to_string(&event) {
            Ok(p) => p,
            Err(e) => {
                error!(
                    event_type = event_type,
                    error = %e,
                    "Failed to serialize event for Kafka"
                );
                return;
            }
        };

        match self
            .publish_with_retry(partition_key.clone(), payload)
            .await
        {
            Ok(_) => {
                debug!(
                    event_type = event_type,
                    topic = %self.topic,
                    "Event published to Kafka"
                );
            }
            Err(e) => {
                error!(
                    event_type = event_type,
                    topic = %self.topic,
                    error = %e,
                    "Failed to publish event to Kafka after {} retries",
                    self.max_retries
                );
            }
        }
    }

    async fn publish_all(&self, events: Vec<IamDomainEvent>) {
        for event in events {
            self.publish(event).await;
        }
    }
}
