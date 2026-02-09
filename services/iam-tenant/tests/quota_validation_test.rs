//! Quota 验证回归测试
//!
//! 覆盖 P0/P3 修复：
//! - 领域层 increment() 拒绝负数
//! - 超限检测 is_exceeded()
//! - 工厂方法拒绝负数 limit

use iam_tenant::domain::entities::{TenantId, TenantQuota};

fn create_test_quota(limit: i64) -> TenantQuota {
    TenantQuota::new(
        TenantId::new(),
        "max_users".to_string(),
        limit,
        None,
    )
    .unwrap()
}

// ============================================================
// increment 验证
// ============================================================

#[test]
fn test_increment_negative_amount_rejected() {
    let mut quota = create_test_quota(100);

    let result = quota.increment(-1);
    assert!(result.is_err(), "Negative increment should be rejected");
}

#[test]
fn test_increment_zero_allowed() {
    let mut quota = create_test_quota(100);

    let result = quota.increment(0);
    assert!(result.is_ok(), "Zero increment should be allowed");
    assert_eq!(quota.current_usage, 0);
}

#[test]
fn test_increment_positive_amount() {
    let mut quota = create_test_quota(100);

    quota.increment(10).unwrap();
    assert_eq!(quota.current_usage, 10);

    quota.increment(5).unwrap();
    assert_eq!(quota.current_usage, 15);
}

// ============================================================
// 超限检测
// ============================================================

#[test]
fn test_not_exceeded_when_under_limit() {
    let mut quota = create_test_quota(100);
    quota.increment(50).unwrap();

    assert!(!quota.is_exceeded());
}

#[test]
fn test_not_exceeded_when_at_limit() {
    let mut quota = create_test_quota(100);
    quota.increment(100).unwrap();

    assert!(
        !quota.is_exceeded(),
        "Usage exactly at limit is not exceeded (exceeded means > limit)"
    );
}

#[test]
fn test_exceeded_when_over_limit() {
    let mut quota = create_test_quota(10);
    // 先增加到 8，再增加 5 → 13 > 10
    quota.increment(8).unwrap();
    quota.increment(5).unwrap();

    assert!(quota.is_exceeded(), "Usage over limit should be exceeded");
    assert_eq!(quota.current_usage, 13);
}

// ============================================================
// 工厂方法验证
// ============================================================

#[test]
fn test_new_quota_negative_limit_rejected() {
    let result = TenantQuota::new(
        TenantId::new(),
        "max_users".to_string(),
        -1,
        None,
    );

    assert!(result.is_err(), "Negative limit should be rejected");
}

#[test]
fn test_new_quota_zero_limit_allowed() {
    let result = TenantQuota::new(
        TenantId::new(),
        "max_users".to_string(),
        0,
        None,
    );

    assert!(result.is_ok(), "Zero limit should be allowed");
}

#[test]
fn test_new_quota_starts_at_zero_usage() {
    let quota = create_test_quota(100);
    assert_eq!(quota.current_usage, 0);
}

// ============================================================
// decrement 验证
// ============================================================

#[test]
fn test_decrement_reduces_usage() {
    let mut quota = create_test_quota(100);
    quota.increment(50).unwrap();
    quota.decrement(10).unwrap();

    assert_eq!(quota.current_usage, 40);
}

#[test]
fn test_decrement_negative_amount_rejected() {
    let mut quota = create_test_quota(100);
    quota.increment(50).unwrap();

    let result = quota.decrement(-1);
    assert!(result.is_err(), "Negative decrement should be rejected");
}
