//! 应用层命令定义

mod activate_tenant;
mod check_feature_enabled;
mod check_quota;
mod create_subscription;
mod create_tenant;
mod delete_tenant;
mod downgrade_subscription;
mod start_trial;
mod suspend_tenant;
mod toggle_feature;
mod update_config;
mod update_quota;
mod update_tenant;
mod upgrade_subscription;

// 租户管理员命令（尚未接入 gRPC，保留实现）
#[allow(dead_code)]
mod add_tenant_admin;
#[allow(dead_code)]
mod remove_tenant_admin;
#[allow(dead_code)]
mod update_tenant_admin_role;

pub use activate_tenant::{ActivateTenantCommand, ActivateTenantResponse};
pub use check_feature_enabled::{CheckFeatureEnabledCommand, CheckFeatureEnabledResponse};
pub use check_quota::{CheckQuotaCommand, CheckQuotaResponse};
pub use create_subscription::{CreateSubscriptionCommand, CreateSubscriptionResponse};
pub use create_tenant::{CreateTenantCommand, CreateTenantResponse};
pub use delete_tenant::{DeleteTenantCommand, DeleteTenantResponse};
pub use downgrade_subscription::{DowngradeSubscriptionCommand, DowngradeSubscriptionResponse};
pub use start_trial::{StartTrialCommand, StartTrialResponse};
pub use suspend_tenant::{SuspendTenantCommand, SuspendTenantResponse};
pub use toggle_feature::{ToggleFeatureCommand, ToggleFeatureResponse};
pub use update_config::{UpdateConfigCommand, UpdateConfigResponse};
pub use update_quota::{UpdateQuotaCommand, UpdateQuotaResponse};
pub use update_tenant::{UpdateTenantCommand, UpdateTenantResponse};
pub use upgrade_subscription::{UpgradeSubscriptionCommand, UpgradeSubscriptionResponse};

#[allow(unused_imports)]
pub(crate) use add_tenant_admin::{AddTenantAdminCommand, AddTenantAdminResponse};
#[allow(unused_imports)]
pub(crate) use remove_tenant_admin::{RemoveTenantAdminCommand, RemoveTenantAdminResponse};
#[allow(unused_imports)]
pub(crate) use update_tenant_admin_role::{UpdateTenantAdminRoleCommand, UpdateTenantAdminRoleResponse};
