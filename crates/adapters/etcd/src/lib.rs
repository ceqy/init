//! adapter-etcd - Etcd 服务发现/配置适配器
//!
//! 提供完整的 Etcd 功能支持：
//! - KV 操作
//! - Watch 机制
//! - 分布式锁
//! - 租约管理
//! - 健康检查
//! - 事务操作
//! - 重试机制
//! - 服务注册/发现

mod client;
mod config;
mod discovery;
mod health;
mod lock;
mod registry;
mod retry;
mod watch;

pub use client::*;
pub use config::*;
pub use discovery::*;
pub use health::*;
pub use lock::*;
pub use registry::*;
pub use retry::*;
pub use watch::*;
