#![allow(dead_code)]
// services/iam-tenant/src/domain/repositories/mod.rs

mod feature_flag_repository;
mod subscription_repository;
mod tenant_admin_repository;
mod tenant_config_repository;
mod tenant_quota_repository;
mod tenant_repository;

pub use feature_flag_repository::*;
pub use subscription_repository::*;
pub use tenant_admin_repository::*;
pub use tenant_config_repository::*;
pub use tenant_quota_repository::*;
pub use tenant_repository::*;
