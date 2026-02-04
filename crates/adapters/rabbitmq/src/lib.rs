//! adapter-rabbitmq - RabbitMQ 消息队列适配器
//!
//! 提供完整的 RabbitMQ 功能支持：
//! - 连接管理
//! - 消息发布/消费
//! - 死信队列
//! - Exchange 管理
//! - 重试机制
//! - 健康检查

mod client;
mod config;
mod consumer;
mod dlq;
mod exchange;
mod health;
mod publisher;
mod retry;

pub use client::*;
pub use config::*;
pub use dlq::*;
pub use exchange::*;
pub use health::*;
pub use retry::*;

// Note: consumer and publisher modules add methods to RabbitMQClient via impl blocks
// They don't export any additional public types
