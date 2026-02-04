//! adapter-elasticsearch - Elasticsearch 搜索适配器
//!
//! 提供完整的 Elasticsearch 功能支持：
//! - 索引管理
//! - 文档 CRUD
//! - 搜索查询
//! - 健康检查

mod client;
mod config;
mod health;

pub use client::*;
pub use config::*;
pub use health::*;
