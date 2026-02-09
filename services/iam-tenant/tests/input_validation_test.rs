//! 输入验证回归测试
//!
//! 覆盖 email、domain、CIDR 验证加固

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

// ============================================================
// Email 验证
// ============================================================

#[test]
fn test_valid_email_accepted() {
    let result = Tenant::new_self_service(
        "valid-email".to_string(),
        "Test".to_string(),
        "user@example.com".to_string(),
        Uuid::now_v7(),
    );
    assert!(result.is_ok());
}

#[test]
fn test_email_without_at_rejected() {
    let result = Tenant::new_self_service(
        "no-at-email".to_string(),
        "Test".to_string(),
        "userexample.com".to_string(),
        Uuid::now_v7(),
    );
    assert!(result.is_err());
}

#[test]
fn test_email_empty_local_part_rejected() {
    let result = Tenant::new_self_service(
        "empty-local".to_string(),
        "Test".to_string(),
        "@example.com".to_string(),
        Uuid::now_v7(),
    );
    assert!(result.is_err());
}

#[test]
fn test_email_no_dot_in_domain_rejected() {
    let result = Tenant::new_self_service(
        "no-dot-domain".to_string(),
        "Test".to_string(),
        "user@localhost".to_string(),
        Uuid::now_v7(),
    );
    assert!(result.is_err());
}

#[test]
fn test_email_domain_starts_with_dot_rejected() {
    let result = Tenant::new_self_service(
        "dot-start".to_string(),
        "Test".to_string(),
        "user@.example.com".to_string(),
        Uuid::now_v7(),
    );
    assert!(result.is_err());
}

#[test]
fn test_email_domain_ends_with_dot_rejected() {
    let result = Tenant::new_self_service(
        "dot-end".to_string(),
        "Test".to_string(),
        "user@example.com.".to_string(),
        Uuid::now_v7(),
    );
    assert!(result.is_err());
}

#[test]
fn test_email_empty_rejected() {
    let result = Tenant::new_self_service(
        "empty-email".to_string(),
        "Test".to_string(),
        "".to_string(),
        Uuid::now_v7(),
    );
    assert!(result.is_err());
}

// ============================================================
// Domain 验证
// ============================================================

#[test]
fn test_valid_domain_accepted() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("example.com".to_string());
    assert!(result.is_ok());
}

#[test]
fn test_subdomain_accepted() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("app.example.com".to_string());
    assert!(result.is_ok());
}

#[test]
fn test_domain_no_dot_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("localhost".to_string());
    assert!(result.is_err());
}

#[test]
fn test_domain_empty_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("".to_string());
    assert!(result.is_err());
}

#[test]
fn test_domain_label_starts_with_hyphen_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("-example.com".to_string());
    assert!(result.is_err());
}

#[test]
fn test_domain_label_ends_with_hyphen_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("example-.com".to_string());
    assert!(result.is_err());
}

#[test]
fn test_domain_empty_label_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("example..com".to_string());
    assert!(result.is_err());
}

#[test]
fn test_domain_numeric_tld_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("example.123".to_string());
    assert!(result.is_err());
}

#[test]
fn test_domain_special_chars_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.set_custom_domain("exam ple.com".to_string());
    assert!(result.is_err());
}

// ============================================================
// CIDR 验证
// ============================================================

#[test]
fn test_valid_cidr_accepted() {
    let mut tenant = create_test_tenant();
    let result = tenant.add_ip_whitelist("192.168.1.0/24".to_string());
    assert!(result.is_ok());
}

#[test]
fn test_valid_ip_without_prefix_accepted() {
    let mut tenant = create_test_tenant();
    let result = tenant.add_ip_whitelist("10.0.0.1".to_string());
    assert!(result.is_ok());
}

#[test]
fn test_cidr_invalid_octet_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.add_ip_whitelist("999.168.1.0/24".to_string());
    assert!(result.is_err());
}

#[test]
fn test_cidr_too_few_octets_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.add_ip_whitelist("192.168.1/24".to_string());
    assert!(result.is_err());
}

#[test]
fn test_cidr_prefix_too_large_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.add_ip_whitelist("192.168.1.0/33".to_string());
    assert!(result.is_err());
}

#[test]
fn test_cidr_non_numeric_prefix_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.add_ip_whitelist("192.168.1.0/abc".to_string());
    assert!(result.is_err());
}

#[test]
fn test_cidr_garbage_input_rejected() {
    let mut tenant = create_test_tenant();
    let result = tenant.add_ip_whitelist("not-an-ip".to_string());
    assert!(result.is_err());
}

#[test]
fn test_cidr_duplicate_not_added() {
    let mut tenant = create_test_tenant();
    tenant.add_ip_whitelist("10.0.0.0/8".to_string()).unwrap();
    tenant.add_ip_whitelist("10.0.0.0/8".to_string()).unwrap();
    assert_eq!(tenant.ip_whitelist.len(), 1);
}
