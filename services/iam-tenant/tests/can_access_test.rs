//! can_access 回归测试
//!
//! 覆盖 P0 修复：can_access() 必须对 ACTIVE、TRIAL、PAYMENT_OVERDUE 返回 true，
//! 对其他状态返回 false。之前的 bug 是遗漏了 PAYMENT_OVERDUE。

use iam_tenant::domain::entities::Tenant;
use uuid::Uuid;

fn create_test_tenant() -> Tenant {
    Tenant::new_self_service(
        "test-tenant".to_string(),
        "Test Tenant".to_string(),
        "admin@test.com".to_string(),
        Uuid::now_v7(),
    )
    .unwrap()
}

#[test]
fn test_active_tenant_can_access() {
    let mut tenant = create_test_tenant();
    tenant.activate().unwrap();

    assert!(tenant.can_access(), "ACTIVE tenant should have access");
}

#[test]
fn test_trial_tenant_can_access() {
    let mut tenant = create_test_tenant();
    tenant.start_trial(30).unwrap();

    assert!(tenant.can_access(), "TRIAL tenant should have access");
}

/// 这是之前被遗漏的状态 — P0 修复的核心回归测试
#[test]
fn test_payment_overdue_tenant_can_access() {
    let mut tenant = create_test_tenant();
    tenant.activate().unwrap();
    tenant.mark_payment_overdue().unwrap();

    assert!(
        tenant.can_access(),
        "PAYMENT_OVERDUE tenant should still have access (grace period)"
    );
}

#[test]
fn test_pending_verification_tenant_cannot_access() {
    let tenant = create_test_tenant();
    // 新创建的租户状态为 PendingVerification

    assert!(
        !tenant.can_access(),
        "PENDING_VERIFICATION tenant should not have access"
    );
}

#[test]
fn test_suspended_tenant_cannot_access() {
    let mut tenant = create_test_tenant();
    tenant.activate().unwrap();
    tenant.suspend("Policy violation".to_string()).unwrap();

    assert!(!tenant.can_access(), "SUSPENDED tenant should not have access");
}

#[test]
fn test_offboarding_tenant_cannot_access() {
    let mut tenant = create_test_tenant();
    tenant.activate().unwrap();
    tenant.start_offboarding().unwrap();

    assert!(
        !tenant.can_access(),
        "OFFBOARDING tenant should not have access"
    );
}

#[test]
fn test_archived_tenant_cannot_access() {
    let mut tenant = create_test_tenant();
    tenant.activate().unwrap();
    tenant.start_offboarding().unwrap();
    tenant.archive().unwrap();

    assert!(!tenant.can_access(), "ARCHIVED tenant should not have access");
}

#[test]
fn test_deleted_tenant_cannot_access() {
    let mut tenant = create_test_tenant();
    tenant.activate().unwrap();
    tenant.start_offboarding().unwrap();
    tenant.archive().unwrap();
    tenant.delete().unwrap();

    assert!(!tenant.can_access(), "DELETED tenant should not have access");
}
