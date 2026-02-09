//! IAM 租户管理服务
//!
//! ## 模块结构
//! - `domain`: 领域层 - 实体、领域事件、值对象
//! - `application`: 应用层 - 命令、查询、处理器
//! - `infrastructure`: 基础设施层 - 持久化、缓存、外部服务
//! - `api`: 表现层 - gRPC 服务

pub mod api;
pub mod application;
pub mod config;
pub mod domain;
pub mod error;
pub mod infrastructure;
