//! 错误类型定义

use errors::AppError;

// 重新导出领域层的错误类型（通过公共 re-export）
pub use crate::domain::entities::TenantError as DomainTenantError;
pub use crate::domain::entities::SubscriptionError;
pub use crate::domain::entities::QuotaError;
pub use crate::domain::entities::FeatureFlagError;
pub use crate::domain::entities::TenantConfigError;

/// 租户服务错误类型（应用层）
#[derive(Debug, thiserror::Error)]
pub enum TenantError {
    #[error("Tenant not found: {0}")]
    NotFound(String),

    #[error("Tenant code already exists: {0}")]
    CodeAlreadyExists(String),

    #[error("Invalid tenant code: {0}")]
    InvalidCode(String),

    #[error("Invalid tenant status: {0}")]
    InvalidStatus(String),

    #[error("Tenant is not active")]
    NotActive,

    #[error("Tenant is suspended")]
    Suspended,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Business rule violation: {0}")]
    BusinessRule(String),
}

impl From<TenantError> for AppError {
    fn from(err: TenantError) -> Self {
        match err {
            TenantError::NotFound(msg) => AppError::not_found(msg),
            TenantError::CodeAlreadyExists(msg) => AppError::conflict(msg),
            TenantError::InvalidCode(msg) => AppError::validation(msg),
            TenantError::InvalidStatus(msg) => AppError::validation(msg),
            TenantError::NotActive => AppError::forbidden("Tenant is not active"),
            TenantError::Suspended => AppError::forbidden("Tenant is suspended"),
            TenantError::Validation(msg) => AppError::validation(msg),
            TenantError::BusinessRule(msg) => AppError::internal(msg),
        }
    }
}

// 领域错误到应用错误的转换
impl From<DomainTenantError> for AppError {
    fn from(err: DomainTenantError) -> Self {
        match err {
            DomainTenantError::NotFound(msg) => AppError::not_found(msg),
            DomainTenantError::SlugAlreadyExists(msg) => AppError::conflict(msg),
            DomainTenantError::DomainAlreadyExists(msg) => AppError::conflict(msg),
            DomainTenantError::Validation(msg) => AppError::validation(msg),
            DomainTenantError::BusinessRule(msg) => AppError::internal(msg),
            DomainTenantError::InvalidStatusTransition { current, target } => {
                AppError::validation(format!(
                    "Invalid status transition from {:?} to {:?}",
                    current, target
                ))
            }
        }
    }
}

impl From<SubscriptionError> for AppError {
    fn from(err: SubscriptionError) -> Self {
        match err {
            SubscriptionError::Validation(msg) => AppError::validation(msg),
            SubscriptionError::BusinessRule(msg) => AppError::internal(msg),
            SubscriptionError::InvalidUpgrade => AppError::validation("Invalid subscription upgrade"),
            SubscriptionError::InvalidDowngrade => AppError::validation("Invalid subscription downgrade"),
            SubscriptionError::CannotRenewInactiveSubscription => AppError::validation("Cannot renew inactive subscription"),
        }
    }
}

impl From<QuotaError> for AppError {
    fn from(err: QuotaError) -> Self {
        match err {
            QuotaError::Exceeded { quota_key, limit, usage } => {
                AppError::forbidden(format!(
                    "Quota exceeded for {}: limit={}, usage={}",
                    quota_key, limit, usage
                ))
            }
            QuotaError::Validation(msg) => AppError::validation(msg),
            QuotaError::BusinessRule(msg) => AppError::internal(msg),
        }
    }
}

impl From<FeatureFlagError> for AppError {
    fn from(err: FeatureFlagError) -> Self {
        match err {
            FeatureFlagError::Validation(msg) => AppError::validation(msg),
            FeatureFlagError::BusinessRule(msg) => AppError::internal(msg),
            FeatureFlagError::AlreadyEnabled => AppError::validation("Feature is already enabled"),
            FeatureFlagError::AlreadyDisabled => AppError::validation("Feature is already disabled"),
        }
    }
}

impl From<TenantConfigError> for AppError {
    fn from(err: TenantConfigError) -> Self {
        match err {
            TenantConfigError::Validation(msg) => AppError::validation(msg),
            TenantConfigError::BusinessRule(msg) => AppError::internal(msg),
        }
    }
}
