//! Tenant 完整生命周期状态机测试
//!
//! 覆盖所有合法状态转换路径和非法转换拒绝

use iam_tenant::domain::entities::{Tenant, TenantStatus};
use uuid::Uuid;

fn create_pending_tenant() -> Tenant {
    Tenant::new_self_service(
        "lifecycle-test".to_string(),
        "Lifecycle Test Corp".to_string(),
        "admin@lifecycle.com".to_string(),
        Uuid::new_v4(),
    )
    .unwrap()
}

fn create_active_tenant() -> Tenant {
    let mut t = create_pending_tenant();
    t.start_trial(14).unwrap();
    t.activate().unwrap();
    t
}

// =============================================================================
// 完整生命周期链路
// =============================================================================

#[test]
fn test_full_lifecycle_happy_path() {
    let mut tenant = create_pending_tenant();
    assert_eq!(tenant.status, TenantStatus::PendingVerification);

    // PendingVerification → Trial
    let event = tenant.start_trial(14).unwrap();
    assert_eq!(tenant.status, TenantStatus::Trial);
    assert!(tenant.trial_start_date.is_some());
    assert!(tenant.trial_end_date.is_some());
    assert!(format!("{:?}", event).contains("TrialStarted"));

    // Trial → Active
    let event = tenant.activate().unwrap();
    assert_eq!(tenant.status, TenantStatus::Active);
    assert!(format!("{:?}", event).contains("Activated"));

    // Active → Suspended
    let event = tenant.suspend("Non-payment".to_string()).unwrap();
    assert_eq!(tenant.status, TenantStatus::Suspended);
    assert!(format!("{:?}", event).contains("Suspended"));

    // Suspended → Active (resume)
    let event = tenant.resume().unwrap();
    assert_eq!(tenant.status, TenantStatus::Active);
    assert!(format!("{:?}", event).contains("Resumed"));

    // Active → PaymentOverdue
    let event = tenant.mark_payment_overdue().unwrap();
    assert_eq!(tenant.status, TenantStatus::PaymentOverdue);
    assert!(format!("{:?}", event).contains("PaymentOverdue"));

    // PaymentOverdue → Offboarding
    let event = tenant.start_offboarding().unwrap();
    assert_eq!(tenant.status, TenantStatus::Offboarding);
    assert!(format!("{:?}", event).contains("OffboardingStarted"));

    // Offboarding → Archived
    let event = tenant.archive().unwrap();
    assert_eq!(tenant.status, TenantStatus::Archived);
    assert!(format!("{:?}", event).contains("Archived"));

    // Archived → Deleted
    let event = tenant.delete().unwrap();
    assert_eq!(tenant.status, TenantStatus::Deleted);
    assert!(format!("{:?}", event).contains("Deleted"));
}

#[test]
fn test_direct_activate_from_pending() {
    let mut tenant = create_pending_tenant();
    assert_eq!(tenant.status, TenantStatus::PendingVerification);

    // PendingVerification → Active (skip trial)
    let event = tenant.activate().unwrap();
    assert_eq!(tenant.status, TenantStatus::Active);
    assert!(format!("{:?}", event).contains("Activated"));
}

#[test]
fn test_active_to_offboarding_directly() {
    let mut tenant = create_active_tenant();

    // Active → Offboarding (skip suspend)
    let event = tenant.start_offboarding().unwrap();
    assert_eq!(tenant.status, TenantStatus::Offboarding);
    assert!(format!("{:?}", event).contains("OffboardingStarted"));
}

#[test]
fn test_region_migration() {
    let mut tenant = create_active_tenant();
    let old_region = tenant.region_id;
    let new_region = Uuid::new_v4();

    let event = tenant.migrate_region(new_region).unwrap();
    assert_eq!(tenant.region_id, new_region);
    assert_ne!(tenant.region_id, old_region);
    assert!(format!("{:?}", event).contains("RegionMigrated"));
}

// =============================================================================
// 非法状态转换
// =============================================================================

#[test]
fn test_cannot_activate_suspended() {
    let mut tenant = create_active_tenant();
    tenant.suspend("Test".to_string()).unwrap();
    assert_eq!(tenant.status, TenantStatus::Suspended);

    // Suspended → Active via activate() should fail
    assert!(tenant.activate().is_err());
}

#[test]
fn test_cannot_suspend_deleted() {
    let mut tenant = create_active_tenant();
    tenant.start_offboarding().unwrap();
    tenant.archive().unwrap();
    tenant.delete().unwrap();
    assert_eq!(tenant.status, TenantStatus::Deleted);

    // Deleted → Suspended should fail
    assert!(tenant.suspend("Test".to_string()).is_err());
}

#[test]
fn test_cannot_resume_active() {
    let mut tenant = create_active_tenant();

    // Active → resume should fail (not suspended)
    assert!(tenant.resume().is_err());
}

#[test]
fn test_cannot_mark_overdue_when_not_active() {
    let mut tenant = create_active_tenant();
    tenant.suspend("Test".to_string()).unwrap();

    // Suspended → PaymentOverdue should fail
    assert!(tenant.mark_payment_overdue().is_err());
}

#[test]
fn test_cannot_archive_active() {
    let mut tenant = create_active_tenant();

    // Active → Archived should fail (must offboard first)
    assert!(tenant.archive().is_err());
}

#[test]
fn test_cannot_delete_active() {
    let mut tenant = create_active_tenant();

    // Active → Deleted should fail (must archive first)
    assert!(tenant.delete().is_err());
}

#[test]
fn test_cannot_offboard_deleted() {
    let mut tenant = create_active_tenant();
    tenant.start_offboarding().unwrap();
    tenant.archive().unwrap();
    tenant.delete().unwrap();
    assert_eq!(tenant.status, TenantStatus::Deleted);

    // Deleted → Offboarding should fail
    assert!(tenant.start_offboarding().is_err());
}

#[test]
fn test_cannot_offboard_archived() {
    let mut tenant = create_active_tenant();
    tenant.start_offboarding().unwrap();
    tenant.archive().unwrap();
    assert_eq!(tenant.status, TenantStatus::Archived);

    // Archived → Offboarding should fail
    assert!(tenant.start_offboarding().is_err());
}

// =============================================================================
// 事件内容验证
// =============================================================================

#[test]
fn test_suspend_event_contains_reason() {
    let mut tenant = create_active_tenant();
    let event = tenant.suspend("Payment failed".to_string()).unwrap();
    let debug = format!("{:?}", event);
    assert!(debug.contains("Payment failed"));
}

#[test]
fn test_offboarding_event_contains_old_status() {
    let mut tenant = create_active_tenant();
    let event = tenant.start_offboarding().unwrap();
    let debug = format!("{:?}", event);
    assert!(debug.contains("ACTIVE"));
}

#[test]
fn test_trial_duration() {
    let mut tenant = create_pending_tenant();
    tenant.start_trial(30).unwrap();

    let start = tenant.trial_start_date.unwrap();
    let end = tenant.trial_end_date.unwrap();
    let duration = end - start;
    assert_eq!(duration.num_days(), 30);
}
