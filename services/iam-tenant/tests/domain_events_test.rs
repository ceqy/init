//! 领域事件测试

use event_core::DomainEvent;
use iam_tenant::domain::events::{
    FeatureFlagEvent, QuotaEvent, SubscriptionEvent, TenantConfigEvent, TenantEvent,
};

// ============================================================
// TenantEvent
// ============================================================

#[test]
fn test_tenant_created_event() {
    let event = TenantEvent::Created {
        id: "t-1".to_string(),
        slug: "acme".to_string(),
        name: "Acme Corp".to_string(),
        email: "admin@acme.com".to_string(),
        region_id: "us-east-1".to_string(),
    };

    assert_eq!(event.event_type(), "TenantCreated");
    assert_eq!(event.aggregate_type(), "Tenant");
    assert_eq!(event.aggregate_id(), "t-1");
}

#[test]
fn test_tenant_suspended_event() {
    let event = TenantEvent::Suspended {
        id: "t-2".to_string(),
        slug: "beta".to_string(),
        reason: "Payment failed".to_string(),
        old_status: "ACTIVE".to_string(),
    };

    assert_eq!(event.event_type(), "TenantSuspended");
    assert_eq!(event.aggregate_type(), "Tenant");
    assert_eq!(event.aggregate_id(), "t-2");
}

#[test]
fn test_tenant_activated_event() {
    let event = TenantEvent::Activated {
        id: "t-3".to_string(),
        slug: "gamma".to_string(),
        name: "Gamma Inc".to_string(),
        old_status: "TRIAL".to_string(),
    };

    assert_eq!(event.event_type(), "TenantActivated");
    assert_eq!(event.aggregate_type(), "Tenant");
}

#[test]
fn test_tenant_deleted_event() {
    let event = TenantEvent::Deleted {
        id: "t-4".to_string(),
        slug: "old-tenant".to_string(),
    };

    assert_eq!(event.event_type(), "TenantDeleted");
    assert_eq!(event.aggregate_type(), "Tenant");
}

// ============================================================
// SubscriptionEvent
// ============================================================

#[test]
fn test_subscription_created_event() {
    let event = SubscriptionEvent::Created {
        id: "s-1".to_string(),
        tenant_id: "t-1".to_string(),
        plan_id: "Pro".to_string(),
    };

    assert_eq!(event.event_type(), "SubscriptionCreated");
    assert_eq!(event.aggregate_type(), "Subscription");
    assert_eq!(event.aggregate_id(), "s-1");
}

#[test]
fn test_subscription_plan_upgraded_event() {
    let event = SubscriptionEvent::PlanUpgraded {
        id: "s-2".to_string(),
        tenant_id: "t-1".to_string(),
        old_plan: "Growth".to_string(),
        new_plan: "Pro".to_string(),
    };

    assert_eq!(event.event_type(), "SubscriptionPlanUpgraded");
    assert_eq!(event.aggregate_type(), "Subscription");
}

#[test]
fn test_subscription_canceled_event() {
    let event = SubscriptionEvent::Canceled {
        id: "s-3".to_string(),
        tenant_id: "t-1".to_string(),
        immediate: true,
    };

    assert_eq!(event.event_type(), "SubscriptionCanceled");
    assert_eq!(event.aggregate_type(), "Subscription");
}

// ============================================================
// QuotaEvent
// ============================================================

#[test]
fn test_quota_created_event() {
    let event = QuotaEvent::Created {
        id: "q-1".to_string(),
        tenant_id: "t-1".to_string(),
        quota_key: "max_users".to_string(),
        limit: 100,
    };

    assert_eq!(event.event_type(), "QuotaCreated");
    assert_eq!(event.aggregate_type(), "TenantQuota");
    assert_eq!(event.aggregate_id(), "q-1");
}

#[test]
fn test_quota_exceeded_event() {
    let event = QuotaEvent::Exceeded {
        id: "q-2".to_string(),
        tenant_id: "t-1".to_string(),
        quota_key: "storage_gb".to_string(),
        limit: 50,
        usage: 55,
    };

    assert_eq!(event.event_type(), "QuotaExceeded");
    assert_eq!(event.aggregate_type(), "TenantQuota");
}

// ============================================================
// FeatureFlagEvent
// ============================================================

#[test]
fn test_feature_flag_enabled_event() {
    let event = FeatureFlagEvent::Enabled {
        id: "ff-1".to_string(),
        tenant_id: "t-1".to_string(),
        feature_key: "dark_mode".to_string(),
    };

    assert_eq!(event.event_type(), "FeatureFlagEnabled");
    assert_eq!(event.aggregate_type(), "FeatureFlag");
    assert_eq!(event.aggregate_id(), "ff-1");
}

#[test]
fn test_feature_flag_disabled_event() {
    let event = FeatureFlagEvent::Disabled {
        id: "ff-2".to_string(),
        tenant_id: "t-1".to_string(),
        feature_key: "beta_feature".to_string(),
    };

    assert_eq!(event.event_type(), "FeatureFlagDisabled");
    assert_eq!(event.aggregate_type(), "FeatureFlag");
}

// ============================================================
// TenantConfigEvent
// ============================================================

#[test]
fn test_tenant_config_updated_event() {
    let event = TenantConfigEvent::Updated {
        id: "tc-1".to_string(),
        tenant_id: "t-1".to_string(),
        config_type: "branding".to_string(),
        config_data: serde_json::json!({"logo": "https://example.com/logo.png"}),
    };

    assert_eq!(event.event_type(), "TenantConfigUpdated");
    assert_eq!(event.aggregate_type(), "TenantConfig");
    assert_eq!(event.aggregate_id(), "tc-1");
}

#[test]
fn test_tenant_config_created_event() {
    let event = TenantConfigEvent::Created {
        id: "tc-2".to_string(),
        tenant_id: "t-1".to_string(),
        config_type: "notification".to_string(),
        config_data: serde_json::json!({"email": true}),
    };

    assert_eq!(event.event_type(), "TenantConfigCreated");
    assert_eq!(event.aggregate_type(), "TenantConfig");
}
