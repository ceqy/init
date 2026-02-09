// services/iam-tenant/src/domain/events/mod.rs

use event_core::DomainEvent;
use serde::{Deserialize, Serialize};

// ============================================================
// 租户事件
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TenantEvent {
    /// 租户创建
    Created {
        id: String,
        slug: String,
        name: String,
        email: String,
        region_id: String,
    },

    /// 租户激活
    Activated {
        id: String,
        slug: String,
        name: String,
        old_status: String,
    },

    /// 试用开始
    TrialStarted {
        id: String,
        slug: String,
        trial_end_date: String,
    },

    /// 租户暂停
    Suspended {
        id: String,
        slug: String,
        reason: String,
        old_status: String,
    },

    /// 租户恢复
    Resumed {
        id: String,
        slug: String,
    },

    /// 支付逾期
    PaymentOverdue {
        id: String,
        slug: String,
    },

    /// 下线开始
    OffboardingStarted {
        id: String,
        slug: String,
        old_status: String,
    },

    /// 租户归档
    Archived {
        id: String,
        slug: String,
    },

    /// 租户删除
    Deleted {
        id: String,
        slug: String,
    },

    /// 租户更新
    Updated {
        id: String,
        slug: String,
    },

    /// 域名更新
    DomainUpdated {
        id: String,
        slug: String,
        domain: String,
    },

    /// 区域迁移
    RegionMigrated {
        id: String,
        slug: String,
        old_region_id: String,
        new_region_id: String,
    },
}

impl DomainEvent for TenantEvent {
    fn event_type(&self) -> &'static str {
        match self {
            Self::Created { .. } => "TenantCreated",
            Self::Activated { .. } => "TenantActivated",
            Self::TrialStarted { .. } => "TenantTrialStarted",
            Self::Suspended { .. } => "TenantSuspended",
            Self::Resumed { .. } => "TenantResumed",
            Self::PaymentOverdue { .. } => "TenantPaymentOverdue",
            Self::OffboardingStarted { .. } => "TenantOffboardingStarted",
            Self::Archived { .. } => "TenantArchived",
            Self::Deleted { .. } => "TenantDeleted",
            Self::Updated { .. } => "TenantUpdated",
            Self::DomainUpdated { .. } => "TenantDomainUpdated",
            Self::RegionMigrated { .. } => "TenantRegionMigrated",
        }
    }

    fn aggregate_id(&self) -> String {
        match self {
            Self::Created { id, .. }
            | Self::Activated { id, .. }
            | Self::TrialStarted { id, .. }
            | Self::Suspended { id, .. }
            | Self::Resumed { id, .. }
            | Self::PaymentOverdue { id, .. }
            | Self::OffboardingStarted { id, .. }
            | Self::Archived { id, .. }
            | Self::Deleted { id, .. }
            | Self::Updated { id, .. }
            | Self::DomainUpdated { id, .. }
            | Self::RegionMigrated { id, .. } => id.clone(),
        }
    }

    fn aggregate_type(&self) -> &'static str {
        "Tenant"
    }
}

// ============================================================
// 订阅事件
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SubscriptionEvent {
    /// 订阅创建
    Created {
        id: String,
        tenant_id: String,
        plan_id: String,
    },

    /// 计划升级
    PlanUpgraded {
        id: String,
        tenant_id: String,
        old_plan: String,
        new_plan: String,
    },

    /// 计划降级
    PlanDowngraded {
        id: String,
        tenant_id: String,
        old_plan: String,
        new_plan: String,
    },

    /// 订阅续订
    Renewed {
        id: String,
        tenant_id: String,
        new_period_end: String,
    },

    /// 支付失败
    PaymentFailed {
        id: String,
        tenant_id: String,
    },

    /// 支付成功
    PaymentSucceeded {
        id: String,
        tenant_id: String,
    },

    /// 订阅取消
    Canceled {
        id: String,
        tenant_id: String,
        immediate: bool,
    },
}

impl DomainEvent for SubscriptionEvent {
    fn event_type(&self) -> &'static str {
        match self {
            Self::Created { .. } => "SubscriptionCreated",
            Self::PlanUpgraded { .. } => "SubscriptionPlanUpgraded",
            Self::PlanDowngraded { .. } => "SubscriptionPlanDowngraded",
            Self::Renewed { .. } => "SubscriptionRenewed",
            Self::PaymentFailed { .. } => "SubscriptionPaymentFailed",
            Self::PaymentSucceeded { .. } => "SubscriptionPaymentSucceeded",
            Self::Canceled { .. } => "SubscriptionCanceled",
        }
    }

    fn aggregate_id(&self) -> String {
        match self {
            Self::Created { id, .. }
            | Self::PlanUpgraded { id, .. }
            | Self::PlanDowngraded { id, .. }
            | Self::Renewed { id, .. }
            | Self::PaymentFailed { id, .. }
            | Self::PaymentSucceeded { id, .. }
            | Self::Canceled { id, .. } => id.clone(),
        }
    }

    fn aggregate_type(&self) -> &'static str {
        "Subscription"
    }
}

// ============================================================
// 配额事件
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuotaEvent {
    /// 配额创建
    Created {
        id: String,
        tenant_id: String,
        quota_key: String,
        limit: i64,
    },

    /// 配额更新
    Updated {
        id: String,
        tenant_id: String,
        quota_key: String,
        usage: i64,
    },

    /// 配额警告 (80%)
    Warning {
        id: String,
        tenant_id: String,
        quota_key: String,
        limit: i64,
        usage: i64,
        threshold: u8,
    },

    /// 配额严重 (90%)
    Critical {
        id: String,
        tenant_id: String,
        quota_key: String,
        limit: i64,
        usage: i64,
        threshold: u8,
    },

    /// 配额超出
    Exceeded {
        id: String,
        tenant_id: String,
        quota_key: String,
        limit: i64,
        usage: i64,
    },

    /// 配额重置
    Reset {
        id: String,
        tenant_id: String,
        quota_key: String,
    },

    /// 限制更新
    LimitUpdated {
        id: String,
        tenant_id: String,
        quota_key: String,
        old_limit: i64,
        new_limit: i64,
    },
}

impl DomainEvent for QuotaEvent {
    fn event_type(&self) -> &'static str {
        match self {
            Self::Created { .. } => "QuotaCreated",
            Self::Updated { .. } => "QuotaUpdated",
            Self::Warning { .. } => "QuotaWarning",
            Self::Critical { .. } => "QuotaCritical",
            Self::Exceeded { .. } => "QuotaExceeded",
            Self::Reset { .. } => "QuotaReset",
            Self::LimitUpdated { .. } => "QuotaLimitUpdated",
        }
    }

    fn aggregate_id(&self) -> String {
        match self {
            Self::Created { id, .. }
            | Self::Updated { id, .. }
            | Self::Warning { id, .. }
            | Self::Critical { id, .. }
            | Self::Exceeded { id, .. }
            | Self::Reset { id, .. }
            | Self::LimitUpdated { id, .. } => id.clone(),
        }
    }

    fn aggregate_type(&self) -> &'static str {
        "TenantQuota"
    }
}

// ============================================================
// 特性开关事件
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FeatureFlagEvent {
    /// 特性创建
    Created {
        id: String,
        tenant_id: String,
        feature_key: String,
        enabled: bool,
    },

    /// 特性启用
    Enabled {
        id: String,
        tenant_id: String,
        feature_key: String,
    },

    /// 特性禁用
    Disabled {
        id: String,
        tenant_id: String,
        feature_key: String,
    },

    /// 配置更新
    ConfigUpdated {
        id: String,
        tenant_id: String,
        feature_key: String,
        config: serde_json::Value,
    },
}

impl DomainEvent for FeatureFlagEvent {
    fn event_type(&self) -> &'static str {
        match self {
            Self::Created { .. } => "FeatureFlagCreated",
            Self::Enabled { .. } => "FeatureFlagEnabled",
            Self::Disabled { .. } => "FeatureFlagDisabled",
            Self::ConfigUpdated { .. } => "FeatureFlagConfigUpdated",
        }
    }

    fn aggregate_id(&self) -> String {
        match self {
            Self::Created { id, .. }
            | Self::Enabled { id, .. }
            | Self::Disabled { id, .. }
            | Self::ConfigUpdated { id, .. } => id.clone(),
        }
    }

    fn aggregate_type(&self) -> &'static str {
        "FeatureFlag"
    }
}

// ============================================================
// 租户配置事件
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TenantConfigEvent {
    /// 配置创建
    Created {
        id: String,
        tenant_id: String,
        config_type: String,
        config_data: serde_json::Value,
    },

    /// 配置更新
    Updated {
        id: String,
        tenant_id: String,
        config_type: String,
        config_data: serde_json::Value,
    },
}

impl DomainEvent for TenantConfigEvent {
    fn event_type(&self) -> &'static str {
        match self {
            Self::Created { .. } => "TenantConfigCreated",
            Self::Updated { .. } => "TenantConfigUpdated",
        }
    }

    fn aggregate_id(&self) -> String {
        match self {
            Self::Created { id, .. } | Self::Updated { id, .. } => id.clone(),
        }
    }

    fn aggregate_type(&self) -> &'static str {
        "TenantConfig"
    }
}
