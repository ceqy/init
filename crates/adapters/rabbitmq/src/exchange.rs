//! Exchange 声明和绑定

use crate::client::RabbitMQClient;
use errors::{AppError, AppResult};
use lapin::options::{
    ExchangeBindOptions, ExchangeDeclareOptions, ExchangeDeleteOptions, ExchangeUnbindOptions,
    QueueBindOptions,
};
use lapin::types::{AMQPValue, FieldTable};
use lapin::ExchangeKind;
use serde::Deserialize;
use tracing::{debug, info};

/// Exchange 类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExchangeType {
    /// 直连交换机 - 精确匹配路由键
    Direct,
    /// 扇出交换机 - 广播到所有绑定队列
    Fanout,
    /// 主题交换机 - 模式匹配路由键 (支持 * 和 #)
    Topic,
    /// 头部交换机 - 基于消息头匹配
    Headers,
}

impl From<ExchangeType> for ExchangeKind {
    fn from(t: ExchangeType) -> Self {
        match t {
            ExchangeType::Direct => ExchangeKind::Direct,
            ExchangeType::Fanout => ExchangeKind::Fanout,
            ExchangeType::Topic => ExchangeKind::Topic,
            ExchangeType::Headers => ExchangeKind::Headers,
        }
    }
}

/// Exchange 配置
#[derive(Debug, Clone)]
pub struct ExchangeConfig {
    /// Exchange 名称
    pub name: String,
    /// Exchange 类型
    pub exchange_type: ExchangeType,
    /// 是否持久化
    pub durable: bool,
    /// 是否自动删除 (无绑定时)
    pub auto_delete: bool,
    /// 是否为内部交换机 (不能直接发布)
    pub internal: bool,
    /// 备用交换机 (消息无法路由时)
    pub alternate_exchange: Option<String>,
}

impl ExchangeConfig {
    /// 创建 Exchange 配置
    pub fn new(name: impl Into<String>, exchange_type: ExchangeType) -> Self {
        Self {
            name: name.into(),
            exchange_type,
            durable: true,
            auto_delete: false,
            internal: false,
            alternate_exchange: None,
        }
    }

    /// 创建直连交换机配置
    pub fn direct(name: impl Into<String>) -> Self {
        Self::new(name, ExchangeType::Direct)
    }

    /// 创建扇出交换机配置
    pub fn fanout(name: impl Into<String>) -> Self {
        Self::new(name, ExchangeType::Fanout)
    }

    /// 创建主题交换机配置
    pub fn topic(name: impl Into<String>) -> Self {
        Self::new(name, ExchangeType::Topic)
    }

    /// 创建头部交换机配置
    pub fn headers(name: impl Into<String>) -> Self {
        Self::new(name, ExchangeType::Headers)
    }

    /// 设置是否持久化
    pub fn with_durable(mut self, durable: bool) -> Self {
        self.durable = durable;
        self
    }

    /// 设置是否自动删除
    pub fn with_auto_delete(mut self, auto_delete: bool) -> Self {
        self.auto_delete = auto_delete;
        self
    }

    /// 设置为内部交换机
    pub fn with_internal(mut self, internal: bool) -> Self {
        self.internal = internal;
        self
    }

    /// 设置备用交换机
    pub fn with_alternate_exchange(mut self, exchange: impl Into<String>) -> Self {
        self.alternate_exchange = Some(exchange.into());
        self
    }

    /// 构建 Exchange 参数
    fn build_args(&self) -> FieldTable {
        let mut args = FieldTable::default();
        if let Some(ref ae) = self.alternate_exchange {
            args.insert(
                "alternate-exchange".into(),
                AMQPValue::LongString(ae.clone().into()),
            );
        }
        args
    }
}

/// 队列绑定配置
#[derive(Debug, Clone)]
pub struct BindingConfig {
    /// 队列名称
    pub queue: String,
    /// Exchange 名称
    pub exchange: String,
    /// 路由键
    pub routing_key: String,
    /// 绑定参数 (用于 headers 交换机)
    pub arguments: Option<FieldTable>,
}

impl BindingConfig {
    /// 创建绑定配置
    pub fn new(
        queue: impl Into<String>,
        exchange: impl Into<String>,
        routing_key: impl Into<String>,
    ) -> Self {
        Self {
            queue: queue.into(),
            exchange: exchange.into(),
            routing_key: routing_key.into(),
            arguments: None,
        }
    }

    /// 设置绑定参数
    pub fn with_arguments(mut self, args: FieldTable) -> Self {
        self.arguments = Some(args);
        self
    }

    /// 添加 headers 匹配参数 (x-match: all)
    pub fn with_headers_all(mut self, headers: Vec<(&str, &str)>) -> Self {
        let mut args = self.arguments.unwrap_or_default();
        args.insert("x-match".into(), AMQPValue::LongString("all".into()));
        for (key, value) in headers {
            args.insert(key.into(), AMQPValue::LongString(value.into()));
        }
        self.arguments = Some(args);
        self
    }

    /// 添加 headers 匹配参数 (x-match: any)
    pub fn with_headers_any(mut self, headers: Vec<(&str, &str)>) -> Self {
        let mut args = self.arguments.unwrap_or_default();
        args.insert("x-match".into(), AMQPValue::LongString("any".into()));
        for (key, value) in headers {
            args.insert(key.into(), AMQPValue::LongString(value.into()));
        }
        self.arguments = Some(args);
        self
    }
}

impl RabbitMQClient {
    /// 声明 Exchange
    pub async fn declare_exchange(&self, config: &ExchangeConfig) -> AppResult<()> {
        debug!(
            "Declaring exchange: {} ({:?})",
            config.name, config.exchange_type
        );

        let options = ExchangeDeclareOptions {
            durable: config.durable,
            auto_delete: config.auto_delete,
            internal: config.internal,
            ..Default::default()
        };

        self.channel()
            .exchange_declare(&config.name, config.exchange_type.into(), options, config.build_args())
            .await
            .map_err(|e| AppError::internal(format!("Failed to declare exchange: {}", e)))?;

        info!("Exchange declared: {}", config.name);
        Ok(())
    }

    /// 删除 Exchange
    pub async fn delete_exchange(&self, name: &str, if_unused: bool) -> AppResult<()> {
        debug!("Deleting exchange: {}", name);

        self.channel()
            .exchange_delete(
                name,
                ExchangeDeleteOptions {
                    if_unused,
                    ..Default::default()
                },
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to delete exchange: {}", e)))?;

        info!("Exchange deleted: {}", name);
        Ok(())
    }

    /// 绑定队列到 Exchange
    pub async fn bind_queue(&self, config: &BindingConfig) -> AppResult<()> {
        debug!(
            "Binding queue {} to exchange {} with key {}",
            config.queue, config.exchange, config.routing_key
        );

        let args = config.arguments.clone().unwrap_or_default();

        self.channel()
            .queue_bind(
                &config.queue,
                &config.exchange,
                &config.routing_key,
                QueueBindOptions::default(),
                args,
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to bind queue: {}", e)))?;

        info!(
            "Queue {} bound to exchange {} with key {}",
            config.queue, config.exchange, config.routing_key
        );
        Ok(())
    }

    /// 解绑队列
    pub async fn unbind_queue(&self, config: &BindingConfig) -> AppResult<()> {
        debug!(
            "Unbinding queue {} from exchange {}",
            config.queue, config.exchange
        );

        let args = config.arguments.clone().unwrap_or_default();

        self.channel()
            .queue_unbind(
                &config.queue,
                &config.exchange,
                &config.routing_key,
                args,
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to unbind queue: {}", e)))?;

        info!("Queue {} unbound from exchange {}", config.queue, config.exchange);
        Ok(())
    }

    /// 绑定 Exchange 到 Exchange (exchange-to-exchange binding)
    pub async fn bind_exchange(
        &self,
        destination: &str,
        source: &str,
        routing_key: &str,
    ) -> AppResult<()> {
        debug!(
            "Binding exchange {} to {} with key {}",
            destination, source, routing_key
        );

        self.channel()
            .exchange_bind(
                destination,
                source,
                routing_key,
                ExchangeBindOptions::default(),
                FieldTable::default(),
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to bind exchange: {}", e)))?;

        info!(
            "Exchange {} bound to {} with key {}",
            destination, source, routing_key
        );
        Ok(())
    }

    /// 解绑 Exchange
    pub async fn unbind_exchange(
        &self,
        destination: &str,
        source: &str,
        routing_key: &str,
    ) -> AppResult<()> {
        debug!("Unbinding exchange {} from {}", destination, source);

        self.channel()
            .exchange_unbind(
                destination,
                source,
                routing_key,
                ExchangeUnbindOptions::default(),
                FieldTable::default(),
            )
            .await
            .map_err(|e| AppError::internal(format!("Failed to unbind exchange: {}", e)))?;

        info!("Exchange {} unbound from {}", destination, source);
        Ok(())
    }

    /// 批量声明 Exchange
    pub async fn declare_exchanges(&self, configs: &[ExchangeConfig]) -> AppResult<()> {
        for config in configs {
            self.declare_exchange(config).await?;
        }
        Ok(())
    }

    /// 批量绑定队列
    pub async fn bind_queues(&self, bindings: &[BindingConfig]) -> AppResult<()> {
        for binding in bindings {
            self.bind_queue(binding).await?;
        }
        Ok(())
    }
}
