//! Subscription Trial 状态回归测试
//!
//! 覆盖 P1 修复：
//! - SubscriptionStatus 新增 Trial 变体（之前 TRIAL 被映射为 Active）
//! - is_active() 对 Trial 返回 true

use iam_tenant::domain::entities::{
    BillingCycle, Subscription, SubscriptionPlan, SubscriptionStatus, TenantId,
};

#[test]
fn test_trial_status_display() {
    assert_eq!(SubscriptionStatus::Trial.to_string(), "TRIAL");
}

#[test]
fn test_active_status_display() {
    assert_eq!(SubscriptionStatus::Active.to_string(), "ACTIVE");
}

#[test]
fn test_all_status_display_values() {
    // 确保所有状态的 Display 输出与数据库 CHECK 约束一致
    assert_eq!(SubscriptionStatus::Trial.to_string(), "TRIAL");
    assert_eq!(SubscriptionStatus::Active.to_string(), "ACTIVE");
    assert_eq!(SubscriptionStatus::PastDue.to_string(), "PAST_DUE");
    assert_eq!(SubscriptionStatus::Canceled.to_string(), "CANCELLED");
    assert_eq!(SubscriptionStatus::Expired.to_string(), "EXPIRED");
}

#[test]
fn test_trial_subscription_is_active() {
    let mut sub =
        Subscription::new(TenantId::new(), SubscriptionPlan::Pro, BillingCycle::Monthly).unwrap();
    // 手动设置为 Trial 状态来模拟从数据库加载
    sub.status = SubscriptionStatus::Trial;

    assert!(
        sub.is_active(),
        "Trial subscription should be considered active"
    );
}

#[test]
fn test_active_subscription_is_active() {
    let sub =
        Subscription::new(TenantId::new(), SubscriptionPlan::Pro, BillingCycle::Monthly).unwrap();
    assert_eq!(sub.status, SubscriptionStatus::Active);
    assert!(sub.is_active());
}

#[test]
fn test_canceled_subscription_is_not_active() {
    let mut sub =
        Subscription::new(TenantId::new(), SubscriptionPlan::Pro, BillingCycle::Monthly).unwrap();
    sub.cancel(true).unwrap();

    assert_eq!(sub.status, SubscriptionStatus::Canceled);
    assert!(
        !sub.is_active(),
        "Canceled subscription should not be active"
    );
}

#[test]
fn test_past_due_subscription_is_not_active() {
    let mut sub =
        Subscription::new(TenantId::new(), SubscriptionPlan::Pro, BillingCycle::Monthly).unwrap();
    sub.mark_payment_failed().unwrap();

    assert_eq!(sub.status, SubscriptionStatus::PastDue);
    assert!(
        !sub.is_active(),
        "PastDue subscription should not be active"
    );
}

#[test]
fn test_new_subscription_defaults_to_active() {
    let sub =
        Subscription::new(TenantId::new(), SubscriptionPlan::Free, BillingCycle::Monthly).unwrap();
    assert_eq!(sub.status, SubscriptionStatus::Active);
}

/// Trial 和 Active 是不同的枚举变体，不应相等
#[test]
fn test_trial_and_active_are_distinct() {
    assert_ne!(SubscriptionStatus::Trial, SubscriptionStatus::Active);
}
