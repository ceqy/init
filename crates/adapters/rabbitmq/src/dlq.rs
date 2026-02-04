//! 死信队列 (Dead Letter Queue) 配置

use crate::client::RabbitMQClient;
use errors::{AppError, AppResult};
use lapin::options::{ExchangeDeclareOptions, QueueBindOptions, QueueDeclareOptions};
use lapin::types::{AMQPValue, FieldTable};
use lapin::ExchangeKind;
use tracing::{debug, info};

/// 死信队列配置
#[derive(Debug, Clone)]
pub struct DlqConfig {
    /// 死信交换机名称
    pub dlx_exchange: String,
    /// 死信队列名称
    pub dlq_name: String,
    /// 死信路由键
    pub dlq_routing_key: String,
    /// 消息 TTL (毫秒)，None 表示不设置
    pub message_ttl: Option<u32>,
    /// 队列最大长度，None 表示不限制
    pub max_length: Option<i64>,
}

impl DlqConfig {
    /// 创建死信队列配置
    pub fn new(source_queue: &str) -> Self {
        Self {
            dlx_exchange: format!("{}.dlx", source_queue),
            dlq_name: format!("{}.dlq", source_queue),
            dlq_routing_key: format!("{}.dead", source_queue),
            message_ttl: None,
            max_length: None,
        }
    }

    /// 设置死信交换机名称
    pub fn with_dlx_exchange(mut self, exchange: impl Into<String>) -> Self {
        self.dlx_exchange = exchange.into();
        self
    }

    /// 设置死信队列名称
    pub fn with_dlq_name(mut self, name: impl Into<String>) -> Self {
        self.dlq_name = name.into();
        self
    }

    /// 设置死信路由键
    pub fn with_routing_key(mut self, key: impl Into<String>) -> Self {
        self.dlq_routing_key = key.into();
        self
    }

    /// 设置消息 TTL
    pub fn with_message_ttl(mut self, ttl_ms: u32) -> Self {
        self.message_ttl = Some(ttl_ms);
        self
    }

    /// 设置队列最大长度
    pub fn with_max_length(mut self, max: i64) -> Self {
        self.max_length = Some(max);
        self
    }

    /// 构建源队列的参数 (用于绑定到死信交换机)
    pub fn build_source_queue_args(&self) -> FieldTable {
        let mut args = FieldTable::default();
        args.insert(
            "x-dead-letter-exchange".into(),
            AMQPValue::LongString(self.dlx_exchange.clone().into()),
        );
        args.insert(
            "x-dead-letter-routing-key".into(),
            AMQPValue::LongString(self.dlq_routing_key.clone().into()),
        );
        args
    }
}

impl RabbitMQClient {
    /// 设置死信队列
    ///
    /// 创建死信交换机和死信队列，并绑定它们
    pub async fn setup_dlq(&self, config: &DlqConfig) -> AppResult<()> {
        debug!("Setting up DLQ: {}", config.dlq_name);

        // 1. 声明死信交换机 (direct 类型)
        self.channel()
            .exchange_declare(
                &config.dlx_exchange,
                ExchangeKind::Direct,
                ExchangeDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await
            .map_err(|e| {
                AppError::internal(format!("Failed to declare DLX exchange: {}", e))
            })?;

        debug!("DLX exchange declared: {}", config.dlx_exchange);

        // 2. 声明死信队列
        let mut dlq_args = FieldTable::default();
        if let Some(ttl) = config.message_ttl {
            dlq_args.insert("x-message-ttl".into(), AMQPValue::LongUInt(ttl));
        }
        if let Some(max_len) = config.max_length {
            dlq_args.insert("x-max-length".into(), AMQPValue::LongLongInt(max_len));
        }

        self.channel()
            .queue_declare(
                &config.dlq_name,
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                dlq_args,
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to declare DLQ: {}", e)))?;

        debug!("DLQ declared: {}", config.dlq_name);

        // 3. 绑定死信队列到死信交换机
        self.channel()
            .queue_bind(
                &config.dlq_name,
                &config.dlx_exchange,
                &config.dlq_routing_key,
                QueueBindOptions::default(),
                FieldTable::default(),
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to bind DLQ: {}", e)))?;

        info!(
            "DLQ setup complete: {} -> {} -> {}",
            config.dlx_exchange, config.dlq_routing_key, config.dlq_name
        );

        Ok(())
    }

    /// 声明带死信配置的队列
    ///
    /// 同时设置死信队列并声明源队列
    pub async fn declare_queue_with_dlq(
        &self,
        queue_name: &str,
        durable: bool,
        dlq_config: &DlqConfig,
    ) -> AppResult<()> {
        // 先设置死信队列
        self.setup_dlq(dlq_config).await?;

        // 声明源队列，带死信参数
        let args = dlq_config.build_source_queue_args();

        self.channel()
            .queue_declare(
                queue_name,
                QueueDeclareOptions {
                    durable,
                    ..Default::default()
                },
                args,
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to declare queue with DLQ: {}", e)))?;

        info!(
            "Queue {} declared with DLQ: {}",
            queue_name, dlq_config.dlq_name
        );

        Ok(())
    }

    /// 从死信队列消费消息 (用于重新处理或分析)
    pub async fn consume_dlq(
        &self,
        dlq_name: &str,
        consumer_tag: &str,
    ) -> AppResult<lapin::Consumer> {
        self.consume(dlq_name, consumer_tag).await
    }
}
