//! 应用层查询定义

mod get_config;
mod get_feature_flag;
mod get_quota;
mod get_subscription;
mod get_tenant;
mod get_tenant_admin;
mod list_quotas;
mod list_tenant_admins;
mod list_tenants;

pub use get_config::{ConfigDto, GetConfigQuery};
pub use get_feature_flag::{FeatureFlagDto, GetFeatureFlagQuery};
pub use get_quota::{GetQuotaQuery, QuotaDto};
pub use get_subscription::{GetSubscriptionQuery, SubscriptionDto};
pub use get_tenant::{GetTenantQuery, TenantDto};
pub use get_tenant_admin::{GetTenantAdminQuery, TenantAdminDto};
pub use list_quotas::{ListQuotasQuery, ListQuotasResponse};
pub use list_tenant_admins::{ListTenantAdminsQuery, ListTenantAdminsResponse};
pub use list_tenants::{ListTenantsQuery, ListTenantsResponse};
