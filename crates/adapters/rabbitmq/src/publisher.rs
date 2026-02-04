//! RabbitMQ 消息发布

use crate::client::RabbitMQClient;
use errors::{AppError, AppResult};
use lapin::options::{BasicPublishOptions, QueueDeclareOptions};
use lapin::types::FieldTable;
use lapin::BasicProperties;
use serde::Serialize;
use tracing::debug;

impl RabbitMQClient {
    /// 声明队列
    pub async fn declare_queue(&self, queue_name: &str, durable: bool) -> AppResult<()> {
        debug!("Declaring queue: {}", queue_name);

        let options = QueueDeclareOptions {
            durable,
            ..Default::default()
        };

        self.channel()
            .queue_declare(queue_name, options, FieldTable::default())
            .await
            .map_err(|e| AppError::internal(format!("Failed to declare queue: {}", e)))?;

        debug!("Queue declared: {}", queue_name);
        Ok(())
    }

    /// 发布消息 (原始字节)
    pub async fn publish_raw(
        &self,
        exchange: &str,
        routing_key: &str,
        payload: &[u8],
    ) -> AppResult<()> {
        debug!("Publishing message to {}/{}", exchange, routing_key);

        self.channel()
            .basic_publish(
                exchange,
                routing_key,
                BasicPublishOptions::default(),
                payload,
                BasicProperties::default()
                    .with_content_type("application/octet-stream".into())
                    .with_delivery_mode(2), // persistent
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to publish message: {}", e)))?
            .await
            .map_err(|e| AppError::internal(format!("Publish confirmation failed: {}", e)))?;

        debug!("Message published successfully");
        Ok(())
    }

    /// 发布 JSON 消息
    pub async fn publish<T: Serialize>(
        &self,
        exchange: &str,
        routing_key: &str,
        message: &T,
    ) -> AppResult<()> {
        let payload = serde_json::to_vec(message)
            .map_err(|e| AppError::internal(format!("Failed to serialize message: {}", e)))?;

        debug!("Publishing JSON message to {}/{}", exchange, routing_key);

        self.channel()
            .basic_publish(
                exchange,
                routing_key,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default()
                    .with_content_type("application/json".into())
                    .with_delivery_mode(2), // persistent
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to publish message: {}", e)))?
            .await
            .map_err(|e| AppError::internal(format!("Publish confirmation failed: {}", e)))?;

        debug!("JSON message published successfully");
        Ok(())
    }

    /// 发布到默认交换机 (直接到队列)
    pub async fn publish_to_queue<T: Serialize>(
        &self,
        queue_name: &str,
        message: &T,
    ) -> AppResult<()> {
        self.publish("", queue_name, message).await
    }
}
