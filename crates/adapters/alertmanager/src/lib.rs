//! adapter-alertmanager - Prometheus Alertmanager 适配器
//!
//! 提供完整的 Alertmanager 告警管理功能：
//! - 发送告警 (send_alert)
//! - 解除告警 (resolve_alert)
//! - 批量告警操作
//! - 静默管理 (silences)
//! - 告警查询
//! - 重试机制
//! - 健康检查

mod alerts;
mod client;
mod config;
mod health;
mod models;
mod retry;
mod silence;

pub use alerts::*;
pub use client::*;
pub use config::*;
pub use health::*;
pub use models::*;
pub use retry::{with_retry, with_retry_count, RetryConfig, RetryExecutor};
pub use silence::*;
