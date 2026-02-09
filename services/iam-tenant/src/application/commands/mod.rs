//! 应用层命令定义

mod activate_tenant;
mod add_tenant_admin;
mod check_feature_enabled;
mod check_quota;
mod create_subscription;
mod create_tenant;
mod delete_tenant;
mod downgrade_subscription;
mod remove_tenant_admin;
mod start_trial;
mod suspend_tenant;
mod toggle_feature;
mod update_config;
mod update_quota;
mod update_tenant;
mod update_tenant_admin_role;
mod upgrade_subscription;

pub use activate_tenant::{ActivateTenantCommand, ActivateTenantResponse};
pub use add_tenant_admin::{AddTenantAdminCommand, AddTenantAdminResponse};
pub use check_feature_enabled::{CheckFeatureEnabledCommand, CheckFeatureEnabledResponse};
pub use check_quota::{CheckQuotaCommand, CheckQuotaResponse};
pub use create_subscription::{CreateSubscriptionCommand, CreateSubscriptionResponse};
pub use create_tenant::{CreateTenantCommand, CreateTenantResponse};
pub use delete_tenant::{DeleteTenantCommand, DeleteTenantResponse};
pub use downgrade_subscription::{DowngradeSubscriptionCommand, DowngradeSubscriptionResponse};
pub use remove_tenant_admin::{RemoveTenantAdminCommand, RemoveTenantAdminResponse};
pub use start_trial::{StartTrialCommand, StartTrialResponse};
pub use suspend_tenant::{SuspendTenantCommand, SuspendTenantResponse};
pub use toggle_feature::{ToggleFeatureCommand, ToggleFeatureResponse};
pub use update_config::{UpdateConfigCommand, UpdateConfigResponse};
pub use update_quota::{UpdateQuotaCommand, UpdateQuotaResponse};
pub use update_tenant::{UpdateTenantCommand, UpdateTenantResponse};
pub use update_tenant_admin_role::{UpdateTenantAdminRoleCommand, UpdateTenantAdminRoleResponse};
pub use upgrade_subscription::{UpgradeSubscriptionCommand, UpgradeSubscriptionResponse};
