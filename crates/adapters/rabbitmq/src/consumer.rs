//! RabbitMQ 消息消费

use crate::client::RabbitMQClient;
use errors::{AppError, AppResult};
use futures::StreamExt;
use lapin::options::{BasicAckOptions, BasicConsumeOptions, BasicNackOptions};
use lapin::types::FieldTable;
use lapin::Consumer;
use serde::de::DeserializeOwned;
use tracing::{debug, error};

impl RabbitMQClient {
    /// 创建消费者
    pub async fn consume(&self, queue_name: &str, consumer_tag: &str) -> AppResult<Consumer> {
        debug!("Creating consumer for queue: {}", queue_name);

        let consumer = self
            .channel()
            .basic_consume(
                queue_name,
                consumer_tag,
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to create consumer: {}", e)))?;

        debug!("Consumer created: {}", consumer_tag);
        Ok(consumer)
    }

    /// 消费消息并处理
    pub async fn consume_with_handler<T, F, Fut>(
        &self,
        queue_name: &str,
        consumer_tag: &str,
        handler: F,
    ) -> AppResult<()>
    where
        T: DeserializeOwned,
        F: Fn(T) -> Fut,
        Fut: std::future::Future<Output = AppResult<()>>,
    {
        let mut consumer = self.consume(queue_name, consumer_tag).await?;

        while let Some(delivery_result) = consumer.next().await {
            match delivery_result {
                Ok(delivery) => {
                    let data = &delivery.data;

                    match serde_json::from_slice::<T>(data) {
                        Ok(message) => {
                            match handler(message).await {
                                Ok(_) => {
                                    // 确认消息
                                    if let Err(e) = delivery.ack(BasicAckOptions::default()).await {
                                        error!("Failed to ack message: {}", e);
                                    }
                                }
                                Err(e) => {
                                    error!("Handler error: {}", e);
                                    // 拒绝并重新入队
                                    if let Err(e) = delivery
                                        .nack(BasicNackOptions {
                                            requeue: true,
                                            ..Default::default()
                                        })
                                        .await
                                    {
                                        error!("Failed to nack message: {}", e);
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            error!("Failed to deserialize message: {}", e);
                            // 拒绝但不重新入队 (无效消息)
                            if let Err(e) = delivery
                                .nack(BasicNackOptions {
                                    requeue: false,
                                    ..Default::default()
                                })
                                .await
                            {
                                error!("Failed to nack message: {}", e);
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Consumer error: {}", e);
                }
            }
        }

        Ok(())
    }
}
