//! adapter-etcd - Etcd 服务发现/配置适配器
//!
//! 提供完整的 Etcd 功能支持：
//! - KV 操作
//! - Watch 机制
//! - 分布式锁
//! - 租约管理
//! - 健康检查

mod client;
mod config;
mod health;
mod lock;

pub use client::*;
pub use config::*;
pub use health::*;
pub use lock::*;
