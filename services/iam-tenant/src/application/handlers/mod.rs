//! 应用层处理器

// 命令处理器
mod activate_tenant_handler;
mod archive_tenant_handler;
mod cancel_subscription_handler;
mod check_feature_enabled_handler;
mod check_quota_handler;
mod create_subscription_handler;
mod create_tenant_handler;
mod delete_tenant_handler;
mod downgrade_subscription_handler;
mod mark_payment_overdue_handler;
mod migrate_region_handler;
mod renew_subscription_handler;
mod reset_quota_handler;
mod resume_tenant_handler;
mod start_offboarding_handler;
mod start_trial_handler;
mod suspend_tenant_handler;
mod toggle_feature_handler;
mod update_config_handler;
mod update_quota_handler;
mod update_tenant_handler;
mod upgrade_subscription_handler;

// 租户管理员处理器
mod add_tenant_admin_handler;
mod remove_tenant_admin_handler;
mod update_tenant_admin_role_handler;

// 查询处理器
mod get_config_handler;
mod get_feature_flag_handler;
mod get_quota_handler;
mod get_subscription_handler;
mod get_tenant_handler;
mod list_quotas_handler;
mod list_tenants_handler;

// 租户管理员查询处理器
mod get_tenant_admin_handler;
mod list_tenant_admins_handler;

// 导出命令处理器
pub use activate_tenant_handler::ActivateTenantHandler;
#[allow(unused_imports)]
pub use archive_tenant_handler::ArchiveTenantHandler;
#[allow(unused_imports)]
pub use cancel_subscription_handler::CancelSubscriptionHandler;
pub use check_feature_enabled_handler::CheckFeatureEnabledHandler;
pub use check_quota_handler::CheckQuotaHandler;
pub use create_subscription_handler::CreateSubscriptionHandler;
pub use create_tenant_handler::CreateTenantHandler;
pub use delete_tenant_handler::DeleteTenantHandler;
pub use downgrade_subscription_handler::DowngradeSubscriptionHandler;
#[allow(unused_imports)]
pub use mark_payment_overdue_handler::MarkPaymentOverdueHandler;
#[allow(unused_imports)]
pub use migrate_region_handler::MigrateRegionHandler;
#[allow(unused_imports)]
pub use renew_subscription_handler::RenewSubscriptionHandler;
#[allow(unused_imports)]
pub use reset_quota_handler::ResetQuotaHandler;
#[allow(unused_imports)]
pub use resume_tenant_handler::ResumeTenantHandler;
#[allow(unused_imports)]
pub use start_offboarding_handler::StartOffboardingHandler;
pub use start_trial_handler::StartTrialHandler;
pub use suspend_tenant_handler::SuspendTenantHandler;
pub use toggle_feature_handler::ToggleFeatureHandler;
pub use update_config_handler::UpdateConfigHandler;
pub use update_quota_handler::UpdateQuotaHandler;
pub use update_tenant_handler::UpdateTenantHandler;
pub use upgrade_subscription_handler::UpgradeSubscriptionHandler;

// 导出查询处理器
pub use get_config_handler::GetConfigHandler;
pub use get_feature_flag_handler::GetFeatureFlagHandler;
pub use get_quota_handler::GetQuotaHandler;
pub use get_subscription_handler::GetSubscriptionHandler;
pub use get_tenant_handler::GetTenantHandler;
pub use list_quotas_handler::ListQuotasHandler;
pub use list_tenants_handler::ListTenantsHandler;

// 导出租户管理员处理器
pub use add_tenant_admin_handler::AddTenantAdminHandler;
pub use remove_tenant_admin_handler::RemoveTenantAdminHandler;
pub use update_tenant_admin_role_handler::UpdateTenantAdminRoleHandler;
pub use get_tenant_admin_handler::GetTenantAdminHandler;
pub use list_tenant_admins_handler::ListTenantAdminsHandler;
