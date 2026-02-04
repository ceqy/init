//! adapter-minio - MinIO/S3 对象存储适配器
//!
//! 提供完整的 MinIO/S3 功能支持：
//! - Bucket 管理
//! - 对象上传/下载
//! - 预签名 URL
//! - 健康检查

mod client;
mod config;
mod health;

pub use client::*;
pub use config::*;
pub use health::*;
