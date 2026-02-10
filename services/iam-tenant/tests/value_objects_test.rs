//! 值对象单元测试
//!
//! 覆盖 Slug、Email、TenantDomain 的验证逻辑和序列化往返

use iam_tenant::domain::value_objects::{Email, Slug, TenantDomain};

// ============================================================
// Slug
// ============================================================

#[test]
fn slug_valid_accepted() {
    assert!(Slug::new("valid-slug-123".to_string()).is_ok());
    assert!(Slug::new("abc".to_string()).is_ok());
    assert!(Slug::new("a".repeat(100)).is_ok());
}

#[test]
fn slug_too_short_rejected() {
    assert!(Slug::new("ab".to_string()).is_err());
    assert!(Slug::new("".to_string()).is_err());
}

#[test]
fn slug_too_long_rejected() {
    assert!(Slug::new("a".repeat(101)).is_err());
}

#[test]
fn slug_invalid_chars_rejected() {
    assert!(Slug::new("Invalid-Slug".to_string()).is_err());
    assert!(Slug::new("has space".to_string()).is_err());
    assert!(Slug::new("has_underscore".to_string()).is_err());
}

#[test]
fn slug_hyphen_start_end_rejected() {
    assert!(Slug::new("-invalid".to_string()).is_err());
    assert!(Slug::new("invalid-".to_string()).is_err());
    assert!(Slug::new("-also-invalid-".to_string()).is_err());
}

#[test]
fn slug_display_and_as_ref() {
    let slug = Slug::new("my-slug".to_string()).unwrap();
    assert_eq!(slug.to_string(), "my-slug");
    assert_eq!(slug.as_ref(), "my-slug");
    let s: String = slug.into();
    assert_eq!(s, "my-slug");
}

#[test]
fn slug_try_from_string() {
    let slug: Result<Slug, _> = "good-slug".to_string().try_into();
    assert!(slug.is_ok());
    let slug: Result<Slug, _> = "AB".to_string().try_into();
    assert!(slug.is_err());
}

// ============================================================
// Email
// ============================================================

#[test]
fn email_valid_accepted() {
    assert!(Email::new("user@example.com".to_string()).is_ok());
    assert!(Email::new("admin+tag@sub.domain.org".to_string()).is_ok());
}

#[test]
fn email_missing_at_rejected() {
    assert!(Email::new("userexample.com".to_string()).is_err());
}

#[test]
fn email_empty_rejected() {
    assert!(Email::new("".to_string()).is_err());
}

#[test]
fn email_empty_local_rejected() {
    assert!(Email::new("@example.com".to_string()).is_err());
}

#[test]
fn email_invalid_domain_rejected() {
    assert!(Email::new("user@localhost".to_string()).is_err());
    assert!(Email::new("user@.example.com".to_string()).is_err());
    assert!(Email::new("user@example.com.".to_string()).is_err());
}

#[test]
fn email_domain_invalid_chars_rejected() {
    assert!(Email::new("user@exam ple.com".to_string()).is_err());
}

#[test]
fn email_display_and_as_ref() {
    let email = Email::new("test@example.com".to_string()).unwrap();
    assert_eq!(email.to_string(), "test@example.com");
    assert_eq!(email.as_ref(), "test@example.com");
    let s: String = email.into();
    assert_eq!(s, "test@example.com");
}

#[test]
fn email_try_from_string() {
    let email: Result<Email, _> = "ok@test.com".to_string().try_into();
    assert!(email.is_ok());
    let email: Result<Email, _> = "nope".to_string().try_into();
    assert!(email.is_err());
}

// ============================================================
// TenantDomain
// ============================================================

#[test]
fn domain_valid_accepted() {
    assert!(TenantDomain::new("example.com".to_string()).is_ok());
    assert!(TenantDomain::new("app.example.com".to_string()).is_ok());
    assert!(TenantDomain::new("my-app.example.co".to_string()).is_ok());
}

#[test]
fn domain_single_label_rejected() {
    assert!(TenantDomain::new("localhost".to_string()).is_err());
}

#[test]
fn domain_empty_rejected() {
    assert!(TenantDomain::new("".to_string()).is_err());
}

#[test]
fn domain_empty_label_rejected() {
    assert!(TenantDomain::new("example..com".to_string()).is_err());
}

#[test]
fn domain_hyphen_start_end_rejected() {
    assert!(TenantDomain::new("-example.com".to_string()).is_err());
    assert!(TenantDomain::new("example-.com".to_string()).is_err());
}

#[test]
fn domain_invalid_chars_rejected() {
    assert!(TenantDomain::new("exam ple.com".to_string()).is_err());
    assert!(TenantDomain::new("exam_ple.com".to_string()).is_err());
}

#[test]
fn domain_numeric_tld_rejected() {
    assert!(TenantDomain::new("example.123".to_string()).is_err());
}

#[test]
fn domain_display_and_as_ref() {
    let domain = TenantDomain::new("example.com".to_string()).unwrap();
    assert_eq!(domain.to_string(), "example.com");
    assert_eq!(domain.as_ref(), "example.com");
    let s: String = domain.into();
    assert_eq!(s, "example.com");
}

#[test]
fn domain_try_from_string() {
    let domain: Result<TenantDomain, _> = "ok.com".to_string().try_into();
    assert!(domain.is_ok());
    let domain: Result<TenantDomain, _> = "nope".to_string().try_into();
    assert!(domain.is_err());
}

// ============================================================
// Serde 往返
// ============================================================

#[test]
fn slug_serde_roundtrip() {
    let slug = Slug::new("my-slug".to_string()).unwrap();
    let json = serde_json::to_string(&slug).unwrap();
    assert_eq!(json, "\"my-slug\"");
    let deserialized: Slug = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, slug);
}

#[test]
fn email_serde_roundtrip() {
    let email = Email::new("test@example.com".to_string()).unwrap();
    let json = serde_json::to_string(&email).unwrap();
    assert_eq!(json, "\"test@example.com\"");
    let deserialized: Email = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, email);
}

#[test]
fn domain_serde_roundtrip() {
    let domain = TenantDomain::new("example.com".to_string()).unwrap();
    let json = serde_json::to_string(&domain).unwrap();
    assert_eq!(json, "\"example.com\"");
    let deserialized: TenantDomain = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, domain);
}
