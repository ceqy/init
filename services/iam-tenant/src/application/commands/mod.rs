//! 应用层命令定义

mod activate_tenant;
mod archive_tenant;
mod cancel_subscription;
mod check_feature_enabled;
mod check_quota;
mod create_subscription;
mod create_tenant;
mod delete_tenant;
mod downgrade_subscription;
mod mark_payment_overdue;
mod migrate_region;
mod renew_subscription;
mod reset_quota;
mod resume_tenant;
mod start_offboarding;
mod start_trial;
mod suspend_tenant;
mod toggle_feature;
mod update_config;
mod update_quota;
mod update_tenant;
mod upgrade_subscription;

// 租户管理员命令
mod add_tenant_admin;
mod remove_tenant_admin;
mod update_tenant_admin_role;

pub use activate_tenant::{ActivateTenantCommand, ActivateTenantResponse};
pub use archive_tenant::{ArchiveTenantCommand, ArchiveTenantResponse};
pub use cancel_subscription::{CancelSubscriptionCommand, CancelSubscriptionResponse};
pub use check_feature_enabled::{CheckFeatureEnabledCommand, CheckFeatureEnabledResponse};
pub use check_quota::{CheckQuotaCommand, CheckQuotaResponse};
pub use create_subscription::{CreateSubscriptionCommand, CreateSubscriptionResponse};
pub use create_tenant::{CreateTenantCommand, CreateTenantResponse};
pub use delete_tenant::{DeleteTenantCommand, DeleteTenantResponse};
pub use downgrade_subscription::{DowngradeSubscriptionCommand, DowngradeSubscriptionResponse};
pub use mark_payment_overdue::{MarkPaymentOverdueCommand, MarkPaymentOverdueResponse};
pub use migrate_region::{MigrateRegionCommand, MigrateRegionResponse};
pub use renew_subscription::{RenewSubscriptionCommand, RenewSubscriptionResponse};
pub use reset_quota::{ResetQuotaCommand, ResetQuotaResponse};
pub use resume_tenant::{ResumeTenantCommand, ResumeTenantResponse};
pub use start_offboarding::{StartOffboardingCommand, StartOffboardingResponse};
pub use start_trial::{StartTrialCommand, StartTrialResponse};
pub use suspend_tenant::{SuspendTenantCommand, SuspendTenantResponse};
pub use toggle_feature::{ToggleFeatureCommand, ToggleFeatureResponse};
pub use update_config::{UpdateConfigCommand, UpdateConfigResponse};
pub use update_quota::{UpdateQuotaCommand, UpdateQuotaResponse};
pub use update_tenant::{UpdateTenantCommand, UpdateTenantResponse};
pub use upgrade_subscription::{UpgradeSubscriptionCommand, UpgradeSubscriptionResponse};

pub use add_tenant_admin::{AddTenantAdminCommand, AddTenantAdminResponse};
pub use remove_tenant_admin::{RemoveTenantAdminCommand, RemoveTenantAdminResponse};
pub use update_tenant_admin_role::{UpdateTenantAdminRoleCommand, UpdateTenantAdminRoleResponse};
