//! 消息重试机制 (基于 header 计数)

use crate::client::RabbitMQClient;
use crate::dlq::DlqConfig;
use errors::{AppError, AppResult};
use futures::StreamExt;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicNackOptions, BasicPublishOptions,
};
use lapin::types::{AMQPValue, FieldTable, ShortString};
use lapin::BasicProperties;
use serde::de::DeserializeOwned;
use serde::Serialize;
use tracing::{debug, error, info, warn};

/// 重试 header 键名
pub const RETRY_COUNT_HEADER: &str = "x-retry-count";
pub const ORIGINAL_EXCHANGE_HEADER: &str = "x-original-exchange";
pub const ORIGINAL_ROUTING_KEY_HEADER: &str = "x-original-routing-key";
pub const FIRST_FAILURE_TIME_HEADER: &str = "x-first-failure-time";
pub const LAST_FAILURE_TIME_HEADER: &str = "x-last-failure-time";
pub const FAILURE_REASON_HEADER: &str = "x-failure-reason";

/// 重试配置
#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// 最大重试次数
    pub max_retries: u32,
    /// 重试延迟策略
    pub delay_strategy: DelayStrategy,
    /// 是否在达到最大重试后发送到死信队列
    pub send_to_dlq: bool,
    /// 死信队列配置 (如果 send_to_dlq 为 true)
    pub dlq_config: Option<DlqConfig>,
}

/// 延迟策略
#[derive(Debug, Clone)]
pub enum DelayStrategy {
    /// 固定延迟 (毫秒)
    Fixed(u32),
    /// 指数退避 (基础延迟毫秒, 最大延迟毫秒)
    Exponential { base_ms: u32, max_ms: u32 },
    /// 自定义延迟序列 (毫秒)
    Custom(Vec<u32>),
    /// 无延迟 (立即重试)
    Immediate,
}

impl DelayStrategy {
    /// 计算第 n 次重试的延迟
    pub fn calculate_delay(&self, retry_count: u32) -> u32 {
        match self {
            DelayStrategy::Fixed(ms) => *ms,
            DelayStrategy::Exponential { base_ms, max_ms } => {
                let delay = base_ms.saturating_mul(2u32.saturating_pow(retry_count));
                delay.min(*max_ms)
            }
            DelayStrategy::Custom(delays) => {
                let index = (retry_count as usize).min(delays.len().saturating_sub(1));
                delays.get(index).copied().unwrap_or(0)
            }
            DelayStrategy::Immediate => 0,
        }
    }
}

impl RetryConfig {
    /// 创建默认重试配置 (3 次重试，指数退避)
    pub fn new(max_retries: u32) -> Self {
        Self {
            max_retries,
            delay_strategy: DelayStrategy::Exponential {
                base_ms: 1000,
                max_ms: 60000,
            },
            send_to_dlq: true,
            dlq_config: None,
        }
    }

    /// 设置延迟策略
    pub fn with_delay_strategy(mut self, strategy: DelayStrategy) -> Self {
        self.delay_strategy = strategy;
        self
    }

    /// 设置是否发送到死信队列
    pub fn with_send_to_dlq(mut self, send: bool) -> Self {
        self.send_to_dlq = send;
        self
    }

    /// 设置死信队列配置
    pub fn with_dlq_config(mut self, config: DlqConfig) -> Self {
        self.dlq_config = Some(config);
        self.send_to_dlq = true;
        self
    }

    /// 使用固定延迟
    pub fn with_fixed_delay(mut self, ms: u32) -> Self {
        self.delay_strategy = DelayStrategy::Fixed(ms);
        self
    }

    /// 使用指数退避
    pub fn with_exponential_backoff(mut self, base_ms: u32, max_ms: u32) -> Self {
        self.delay_strategy = DelayStrategy::Exponential { base_ms, max_ms };
        self
    }
}

/// 重试结果
#[derive(Debug)]
pub enum RetryResult {
    /// 处理成功
    Success,
    /// 需要重试
    Retry { reason: String },
    /// 跳过 (不重试，不发送到 DLQ)
    Skip { reason: String },
    /// 直接发送到 DLQ
    SendToDlq { reason: String },
}

/// 消息重试上下文
#[derive(Debug, Clone)]
pub struct RetryContext {
    /// 当前重试次数
    pub retry_count: u32,
    /// 首次失败时间
    pub first_failure_time: Option<i64>,
    /// 最后失败时间
    pub last_failure_time: Option<i64>,
    /// 原始交换机
    pub original_exchange: Option<String>,
    /// 原始路由键
    pub original_routing_key: Option<String>,
}

impl RetryContext {
    /// 从消息 headers 解析重试上下文
    pub fn from_headers(headers: &FieldTable) -> Self {
        let retry_count = headers
            .inner()
            .get(&ShortString::from(RETRY_COUNT_HEADER))
            .and_then(|v| match v {
                AMQPValue::LongUInt(n) => Some(*n),
                AMQPValue::ShortUInt(n) => Some(*n as u32),
                AMQPValue::LongInt(n) => Some(*n as u32),
                AMQPValue::ShortInt(n) => Some(*n as u32),
                _ => None,
            })
            .unwrap_or(0);

        let first_failure_time = headers
            .inner()
            .get(&ShortString::from(FIRST_FAILURE_TIME_HEADER))
            .and_then(|v| match v {
                AMQPValue::LongLongInt(n) => Some(*n),
                AMQPValue::Timestamp(n) => Some(*n as i64),
                _ => None,
            });

        let last_failure_time = headers
            .inner()
            .get(&ShortString::from(LAST_FAILURE_TIME_HEADER))
            .and_then(|v| match v {
                AMQPValue::LongLongInt(n) => Some(*n),
                AMQPValue::Timestamp(n) => Some(*n as i64),
                _ => None,
            });

        let original_exchange = headers
            .inner()
            .get(&ShortString::from(ORIGINAL_EXCHANGE_HEADER))
            .and_then(|v| match v {
                AMQPValue::LongString(s) => Some(s.to_string()),
                _ => None,
            });

        let original_routing_key = headers
            .inner()
            .get(&ShortString::from(ORIGINAL_ROUTING_KEY_HEADER))
            .and_then(|v| match v {
                AMQPValue::LongString(s) => Some(s.to_string()),
                _ => None,
            });

        Self {
            retry_count,
            first_failure_time,
            last_failure_time,
            original_exchange,
            original_routing_key,
        }
    }

    /// 构建更新后的 headers
    pub fn build_retry_headers(
        &self,
        exchange: &str,
        routing_key: &str,
        failure_reason: &str,
    ) -> FieldTable {
        let mut headers = FieldTable::default();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        // 增加重试计数
        headers.insert(
            RETRY_COUNT_HEADER.into(),
            AMQPValue::LongUInt(self.retry_count + 1),
        );

        // 首次失败时间
        let first_failure = self.first_failure_time.unwrap_or(now);
        headers.insert(
            FIRST_FAILURE_TIME_HEADER.into(),
            AMQPValue::LongLongInt(first_failure),
        );

        // 最后失败时间
        headers.insert(
            LAST_FAILURE_TIME_HEADER.into(),
            AMQPValue::LongLongInt(now),
        );

        // 原始交换机
        let orig_exchange = self
            .original_exchange
            .clone()
            .unwrap_or_else(|| exchange.to_string());
        headers.insert(
            ORIGINAL_EXCHANGE_HEADER.into(),
            AMQPValue::LongString(orig_exchange.into()),
        );

        // 原始路由键
        let orig_routing_key = self
            .original_routing_key
            .clone()
            .unwrap_or_else(|| routing_key.to_string());
        headers.insert(
            ORIGINAL_ROUTING_KEY_HEADER.into(),
            AMQPValue::LongString(orig_routing_key.into()),
        );

        // 失败原因
        headers.insert(
            FAILURE_REASON_HEADER.into(),
            AMQPValue::LongString(failure_reason.into()),
        );

        headers
    }
}

impl RabbitMQClient {
    /// 带重试的消息消费
    pub async fn consume_with_retry<T, F, Fut>(
        &self,
        queue_name: &str,
        consumer_tag: &str,
        retry_config: &RetryConfig,
        handler: F,
    ) -> AppResult<()>
    where
        T: DeserializeOwned + Serialize + Clone,
        F: Fn(T, RetryContext) -> Fut,
        Fut: std::future::Future<Output = RetryResult>,
    {
        // 如果配置了 DLQ，先设置
        if let Some(ref dlq_config) = retry_config.dlq_config {
            self.setup_dlq(dlq_config).await?;
        }

        let mut consumer = self
            .channel()
            .basic_consume(
                queue_name,
                consumer_tag,
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to create consumer: {}", e)))?;

        info!(
            "Started consuming with retry from queue: {} (max_retries: {})",
            queue_name, retry_config.max_retries
        );

        while let Some(delivery_result) = consumer.next().await {
            match delivery_result {
                Ok(delivery) => {
                    let headers = delivery
                        .properties
                        .headers()
                        .clone()
                        .unwrap_or_default();
                    let retry_context = RetryContext::from_headers(&headers);

                    debug!(
                        "Processing message (retry_count: {})",
                        retry_context.retry_count
                    );

                    match serde_json::from_slice::<T>(&delivery.data) {
                        Ok(message) => {
                            let result = handler(message.clone(), retry_context.clone()).await;

                            match result {
                                RetryResult::Success => {
                                    if let Err(e) =
                                        delivery.ack(BasicAckOptions::default()).await
                                    {
                                        error!("Failed to ack message: {}", e);
                                    }
                                }
                                RetryResult::Retry { reason } => {
                                    if retry_context.retry_count < retry_config.max_retries {
                                        // 重新发布消息带更新的 headers
                                        let new_headers = retry_context.build_retry_headers(
                                            &delivery.exchange.to_string(),
                                            &delivery.routing_key.to_string(),
                                            &reason,
                                        );

                                        let delay = retry_config
                                            .delay_strategy
                                            .calculate_delay(retry_context.retry_count);

                                        warn!(
                                            "Retrying message (attempt {}/{}, delay: {}ms): {}",
                                            retry_context.retry_count + 1,
                                            retry_config.max_retries,
                                            delay,
                                            reason
                                        );

                                        // 如果有延迟，等待
                                        if delay > 0 {
                                            tokio::time::sleep(
                                                std::time::Duration::from_millis(delay as u64),
                                            )
                                            .await;
                                        }

                                        // 重新发布
                                        let payload = serde_json::to_vec(&message).unwrap_or_default();
                                        let props = BasicProperties::default()
                                            .with_headers(new_headers)
                                            .with_delivery_mode(2);

                                        if let Err(e) = self
                                            .channel()
                                            .basic_publish(
                                                &delivery.exchange.to_string(),
                                                &delivery.routing_key.to_string(),
                                                BasicPublishOptions::default(),
                                                &payload,
                                                props,
                                            )
                                            .await
                                        {
                                            error!("Failed to republish for retry: {}", e);
                                        }

                                        // Ack 原消息
                                        if let Err(e) =
                                            delivery.ack(BasicAckOptions::default()).await
                                        {
                                            error!("Failed to ack message: {}", e);
                                        }
                                    } else {
                                        // 达到最大重试次数
                                        warn!(
                                            "Max retries ({}) reached, sending to DLQ: {}",
                                            retry_config.max_retries, reason
                                        );
                                        self.handle_max_retries_reached(
                                            &delivery,
                                            retry_config,
                                            &reason,
                                        )
                                        .await;
                                    }
                                }
                                RetryResult::Skip { reason } => {
                                    warn!("Skipping message: {}", reason);
                                    if let Err(e) =
                                        delivery.ack(BasicAckOptions::default()).await
                                    {
                                        error!("Failed to ack skipped message: {}", e);
                                    }
                                }
                                RetryResult::SendToDlq { reason } => {
                                    warn!("Sending message directly to DLQ: {}", reason);
                                    self.handle_max_retries_reached(
                                        &delivery,
                                        retry_config,
                                        &reason,
                                    )
                                    .await;
                                }
                            }
                        }
                        Err(e) => {
                            error!("Failed to deserialize message: {}", e);
                            // 无效消息直接拒绝，不重新入队
                            if let Err(e) = delivery
                                .nack(BasicNackOptions {
                                    requeue: false,
                                    ..Default::default()
                                })
                                .await
                            {
                                error!("Failed to nack invalid message: {}", e);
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

    /// 处理达到最大重试次数的情况
    async fn handle_max_retries_reached(
        &self,
        delivery: &lapin::message::Delivery,
        retry_config: &RetryConfig,
        reason: &str,
    ) {
        if retry_config.send_to_dlq {
            // Nack 不重新入队，让消息进入 DLQ
            if let Err(e) = delivery
                .nack(BasicNackOptions {
                    requeue: false,
                    ..Default::default()
                })
                .await
            {
                error!("Failed to nack message for DLQ: {}", e);
            }
        } else {
            // 直接丢弃
            warn!("Discarding message after max retries: {}", reason);
            if let Err(e) = delivery.ack(BasicAckOptions::default()).await {
                error!("Failed to ack discarded message: {}", e);
            }
        }
    }

    /// 获取消息的重试次数
    pub fn get_retry_count(headers: &FieldTable) -> u32 {
        RetryContext::from_headers(headers).retry_count
    }

    /// 检查是否应该重试
    pub fn should_retry(headers: &FieldTable, max_retries: u32) -> bool {
        Self::get_retry_count(headers) < max_retries
    }

    /// 声明带重试支持的队列 (包含 DLQ)
    pub async fn declare_queue_with_retry(
        &self,
        queue_name: &str,
        retry_config: &RetryConfig,
    ) -> AppResult<()> {
        let dlq_config = retry_config
            .dlq_config
            .clone()
            .unwrap_or_else(|| DlqConfig::new(queue_name));

        self.declare_queue_with_dlq(queue_name, true, &dlq_config)
            .await
    }
}
