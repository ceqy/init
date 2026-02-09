//! TenantAdmin 实体集成测试

use iam_tenant::domain::entities::{AdminRole, TenantAdmin, TenantAdminId, TenantId};
use uuid::Uuid;

// ============================================================
// 工厂方法
// ============================================================

#[test]
fn test_create_tenant_admin() {
    let admin = TenantAdmin::new(
        TenantId::new(),
        Uuid::new_v4(),
        AdminRole::Admin,
        Some(Uuid::new_v4()),
    )
    .unwrap();

    assert_eq!(admin.role, AdminRole::Admin);
    assert!(admin.is_active);
    assert!(admin.invited_by.is_some());
}

#[test]
fn test_create_owner() {
    let admin = TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Owner, None).unwrap();

    assert!(admin.is_owner());
    assert!(admin.can_manage_admins());
    assert!(admin.can_manage_billing());
}

#[test]
fn test_create_billing_admin() {
    let admin =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::BillingAdmin, None).unwrap();

    assert!(!admin.is_owner());
    assert!(!admin.can_manage_admins());
    assert!(admin.can_manage_billing());
}

// ============================================================
// 角色变更
// ============================================================

#[test]
fn test_change_role_admin_to_billing() {
    let mut admin =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Admin, None).unwrap();

    assert!(admin.change_role(AdminRole::BillingAdmin).is_ok());
    assert_eq!(admin.role, AdminRole::BillingAdmin);
}

#[test]
fn test_cannot_demote_owner_via_change_role() {
    let mut admin =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Owner, None).unwrap();

    let result = admin.change_role(AdminRole::Admin);
    assert!(result.is_err());
}

#[test]
fn test_owner_can_change_to_owner() {
    let mut admin =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Owner, None).unwrap();

    // Owner -> Owner is a no-op but should succeed
    assert!(admin.change_role(AdminRole::Owner).is_ok());
}

// ============================================================
// 所有权转移
// ============================================================

#[test]
fn test_transfer_ownership() {
    let mut owner =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Owner, None).unwrap();

    assert!(owner.transfer_ownership().is_ok());
    assert_eq!(owner.role, AdminRole::Admin);
    assert!(!owner.is_owner());
}

#[test]
fn test_transfer_ownership_non_owner_fails() {
    let mut admin =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Admin, None).unwrap();

    assert!(admin.transfer_ownership().is_err());
}

#[test]
fn test_promote_to_owner() {
    let mut admin =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Admin, None).unwrap();

    assert!(admin.promote_to_owner().is_ok());
    assert!(admin.is_owner());
}

#[test]
fn test_promote_already_owner_fails() {
    let mut owner =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Owner, None).unwrap();

    assert!(owner.promote_to_owner().is_err());
}

// ============================================================
// 激活/停用
// ============================================================

#[test]
fn test_deactivate_admin() {
    let mut admin =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Admin, None).unwrap();

    assert!(admin.deactivate().is_ok());
    assert!(!admin.is_active);
}

#[test]
fn test_cannot_deactivate_owner() {
    let mut owner =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Owner, None).unwrap();

    assert!(owner.deactivate().is_err());
    assert!(owner.is_active);
}

#[test]
fn test_reactivate_admin() {
    let mut admin =
        TenantAdmin::new(TenantId::new(), Uuid::new_v4(), AdminRole::Admin, None).unwrap();

    admin.deactivate().unwrap();
    assert!(!admin.is_active);

    admin.activate();
    assert!(admin.is_active);
}

// ============================================================
// ID 和 Display
// ============================================================

#[test]
fn test_tenant_admin_id_display() {
    let id = TenantAdminId::new();
    let s = id.to_string();
    assert!(!s.is_empty());
}

#[test]
fn test_admin_role_display_and_parse() {
    assert_eq!(AdminRole::Owner.to_string(), "Owner");
    assert_eq!(AdminRole::Admin.to_string(), "Admin");
    assert_eq!(AdminRole::BillingAdmin.to_string(), "BillingAdmin");

    assert_eq!("Owner".parse::<AdminRole>().unwrap(), AdminRole::Owner);
    assert_eq!("Admin".parse::<AdminRole>().unwrap(), AdminRole::Admin);
    assert_eq!(
        "BillingAdmin".parse::<AdminRole>().unwrap(),
        AdminRole::BillingAdmin
    );
    assert!("InvalidRole".parse::<AdminRole>().is_err());
}
