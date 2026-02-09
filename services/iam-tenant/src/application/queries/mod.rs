//! 应用层查询定义

mod get_config;
mod get_feature_flag;
mod get_quota;
mod get_subscription;
mod get_tenant;
mod list_quotas;
mod list_tenants;

// 租户管理员查询（尚未接入 gRPC，保留实现）
#[allow(dead_code)]
mod get_tenant_admin;
#[allow(dead_code)]
mod list_tenant_admins;

pub use get_config::{ConfigDto, GetConfigQuery};
pub use get_feature_flag::{FeatureFlagDto, GetFeatureFlagQuery};
pub use get_quota::{GetQuotaQuery, QuotaDto};
pub use get_subscription::{GetSubscriptionQuery, SubscriptionDto};
pub use get_tenant::{GetTenantQuery, TenantDto};
pub use list_quotas::{ListQuotasQuery, ListQuotasResponse};
pub use list_tenants::{ListTenantsQuery, ListTenantsResponse};

#[allow(unused_imports)]
pub(crate) use get_tenant_admin::{GetTenantAdminQuery, TenantAdminDto};
#[allow(unused_imports)]
pub(crate) use list_tenant_admins::{ListTenantAdminsQuery, ListTenantAdminsResponse};
