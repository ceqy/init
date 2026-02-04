//! adapter-minio - MinIO/S3 对象存储适配器
//!
//! 提供完整的 MinIO/S3 功能支持：
//! - Bucket 管理
//! - 对象上传/下载
//! - 预签名 URL
//! - 健康检查
//! - 指数退避重试
//! - 分片上传

mod client;
mod config;
mod health;
mod multipart;
mod retry;

pub use client::*;
pub use config::*;
pub use health::*;
pub use multipart::*;
pub use retry::*;
