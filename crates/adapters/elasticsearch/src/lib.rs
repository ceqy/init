//! adapter-elasticsearch - Elasticsearch 搜索适配器
//!
//! 提供完整的 Elasticsearch 功能支持：
//! - 索引管理（创建/删除/映射）
//! - 文档 CRUD
//! - 搜索查询
//! - 批量操作（索引/更新/删除）
//! - 滚动查询（大数据分页）
//! - 健康检查

mod bulk;
mod client;
mod config;
mod health;
mod index;
mod scroll;

pub use bulk::*;
pub use client::*;
pub use config::*;
pub use health::*;
pub use index::*;
pub use scroll::*;
