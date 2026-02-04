//! 用户持久化实现

pub mod elasticsearch_repository;
pub mod postgres_email_verification_repository;
pub mod postgres_phone_verification_repository;
mod postgres_tenant_repository;
mod postgres_user_repository;
mod tenant_context;

pub use elasticsearch_repository::*;
pub use postgres_email_verification_repository::*;
pub use postgres_phone_verification_repository::*;
pub use postgres_tenant_repository::*;
pub use postgres_user_repository::*;
