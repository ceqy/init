//! 订阅实体集成测试

use iam_tenant::domain::entities::{
    BillingCycle, Subscription, SubscriptionPlan, SubscriptionStatus, TenantId,
};

fn create_active_subscription() -> Subscription {
    Subscription::new(TenantId::new(), SubscriptionPlan::Pro, BillingCycle::Monthly).unwrap()
}

#[test]
fn test_cancel_subscription_immediate() {
    let mut sub = create_active_subscription();

    let event = sub.cancel(true).unwrap();
    assert_eq!(sub.status, SubscriptionStatus::Canceled);
    assert!(sub.canceled_at.is_some());

    // Verify event fields
    match event {
        iam_tenant::domain::events::SubscriptionEvent::Canceled { immediate, .. } => {
            assert!(immediate);
        }
        _ => panic!("Expected Canceled event"),
    }
}

#[test]
fn test_cancel_subscription_at_period_end() {
    let mut sub = create_active_subscription();

    let event = sub.cancel(false).unwrap();
    // Status stays Active, but cancel_at_period_end is set
    assert_eq!(sub.status, SubscriptionStatus::Active);
    assert!(sub.cancel_at_period_end);
    assert!(sub.canceled_at.is_none());

    match event {
        iam_tenant::domain::events::SubscriptionEvent::Canceled { immediate, .. } => {
            assert!(!immediate);
        }
        _ => panic!("Expected Canceled event"),
    }
}

#[test]
fn test_renew_subscription() {
    let mut sub = create_active_subscription();
    let old_period_end = sub.current_period_end;

    let event = sub.renew().unwrap();
    assert!(sub.current_period_end > old_period_end);
    assert_eq!(sub.current_period_start, old_period_end);

    match event {
        iam_tenant::domain::events::SubscriptionEvent::Renewed {
            new_period_end, ..
        } => {
            assert!(!new_period_end.is_empty());
        }
        _ => panic!("Expected Renewed event"),
    }
}

#[test]
fn test_renew_inactive_subscription_fails() {
    let mut sub = create_active_subscription();
    sub.cancel(true).unwrap();

    let result = sub.renew();
    assert!(result.is_err());
}

#[test]
fn test_payment_succeeded_restores_active() {
    let mut sub = create_active_subscription();
    sub.mark_payment_failed().unwrap();
    assert_eq!(sub.status, SubscriptionStatus::PastDue);

    sub.mark_payment_succeeded().unwrap();
    assert_eq!(sub.status, SubscriptionStatus::Active);
}

#[test]
fn test_set_stripe_info() {
    let mut sub = create_active_subscription();
    assert!(sub.stripe_customer_id.is_none());
    assert!(sub.stripe_subscription_id.is_none());

    sub.set_stripe_info("cus_123".to_string(), "sub_456".to_string());
    assert_eq!(sub.stripe_customer_id.as_deref(), Some("cus_123"));
    assert_eq!(sub.stripe_subscription_id.as_deref(), Some("sub_456"));
}

#[test]
fn test_is_expired() {
    let sub = create_active_subscription();
    // Newly created subscription should not be expired (period_end is 30 days out)
    assert!(!sub.is_expired());
}

#[test]
fn test_days_until_expiry() {
    let sub = create_active_subscription();
    let days = sub.days_until_expiry();
    // Monthly subscription: ~29-30 days remaining
    assert!(days >= 29 && days <= 30, "Expected 29-30 days, got {}", days);
}

#[test]
fn test_yearly_subscription_period() {
    let sub =
        Subscription::new(TenantId::new(), SubscriptionPlan::Growth, BillingCycle::Yearly)
            .unwrap();
    let days = sub.days_until_expiry();
    assert!(
        days >= 364 && days <= 365,
        "Expected 364-365 days, got {}",
        days
    );
}

#[test]
fn test_upgrade_then_downgrade() {
    let mut sub = Subscription::new(
        TenantId::new(),
        SubscriptionPlan::Free,
        BillingCycle::Monthly,
    )
    .unwrap();

    sub.upgrade(SubscriptionPlan::Enterprise).unwrap();
    assert_eq!(sub.plan_id, SubscriptionPlan::Enterprise);

    sub.downgrade(SubscriptionPlan::Growth).unwrap();
    assert_eq!(sub.plan_id, SubscriptionPlan::Growth);
}

#[test]
fn test_invalid_upgrade_fails() {
    let mut sub = create_active_subscription(); // Pro
    let result = sub.upgrade(SubscriptionPlan::Free);
    assert!(result.is_err());
}

#[test]
fn test_invalid_downgrade_fails() {
    let mut sub = Subscription::new(
        TenantId::new(),
        SubscriptionPlan::Free,
        BillingCycle::Monthly,
    )
    .unwrap();

    let result = sub.downgrade(SubscriptionPlan::Free);
    assert!(result.is_err());
}
