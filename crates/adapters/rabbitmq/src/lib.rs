//! adapter-rabbitmq - RabbitMQ 消息队列适配器
//!
//! 提供完整的 RabbitMQ 功能支持：
//! - 连接管理
//! - 消息发布/消费
//! - 死信队列
//! - 健康检查

mod client;
mod config;
mod consumer;
mod health;
mod publisher;

pub use client::*;
pub use config::*;
pub use health::*;

// Note: consumer and publisher modules add methods to RabbitMQClient via impl blocks
// They don't export any additional public types
