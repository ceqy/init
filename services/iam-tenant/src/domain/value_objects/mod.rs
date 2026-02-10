//! 值对象
//!
//! 封装验证逻辑的不可变值对象，确保构造即合法。

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::domain::entities::TenantError;

// ============================================================
// Slug
// ============================================================

/// 租户 slug 值对象
///
/// 规则: 3-100 字符，仅小写字母+数字+连字符，不以连字符开头/结尾
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Slug(String);

impl Slug {
    pub fn new(value: String) -> Result<Self, TenantError> {
        if value.is_empty() {
            return Err(TenantError::Validation("Slug cannot be empty".to_string()));
        }

        if value.len() < 3 || value.len() > 100 {
            return Err(TenantError::Validation(
                "Slug must be between 3 and 100 characters".to_string(),
            ));
        }

        if !value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(TenantError::Validation(
                "Slug can only contain lowercase letters, numbers, and hyphens".to_string(),
            ));
        }

        if value.starts_with('-') || value.ends_with('-') {
            return Err(TenantError::Validation(
                "Slug cannot start or end with a hyphen".to_string(),
            ));
        }

        Ok(Self(value))
    }

    /// 从已验证的数据构造（如数据库读取），跳过验证
    pub fn new_unchecked(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Slug {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<Slug> for String {
    fn from(slug: Slug) -> Self {
        slug.0
    }
}

// sqlx Type 实现 - 存储为字符串
impl sqlx::Type<sqlx::Postgres> for Slug {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <String as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for Slug {
    fn encode_by_ref(&self, buf: &mut sqlx::postgres::PgArgumentBuffer) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Send + Sync>> {
        <String as sqlx::Encode<sqlx::Postgres>>::encode_by_ref(&self.0, buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for Slug {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <String as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        Ok(Self::new_unchecked(s))
    }
}

impl TryFrom<String> for Slug {
    type Error = TenantError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

// ============================================================
// Email
// ============================================================

/// 租户联系邮箱值对象
///
/// 规则: 非空，含 `@`，local 非空，domain 含 `.` 且字符合法
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Email(String);

impl Email {
    pub fn new(value: String) -> Result<Self, TenantError> {
        if value.is_empty() {
            return Err(TenantError::Validation("Email cannot be empty".to_string()));
        }

        let parts: Vec<&str> = value.splitn(2, '@').collect();
        if parts.len() != 2 {
            return Err(TenantError::Validation(
                "Invalid email format: missing @".to_string(),
            ));
        }

        let (local, domain) = (parts[0], parts[1]);

        if local.is_empty() {
            return Err(TenantError::Validation(
                "Invalid email format: empty local part".to_string(),
            ));
        }

        if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
            return Err(TenantError::Validation(
                "Invalid email format: invalid domain".to_string(),
            ));
        }

        if !domain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
        {
            return Err(TenantError::Validation(
                "Invalid email format: domain contains invalid characters".to_string(),
            ));
        }

        Ok(Self(value))
    }

    /// 从已验证的数据构造（如数据库读取），跳过验证
    pub fn new_unchecked(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Email {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<Email> for String {
    fn from(email: Email) -> Self {
        email.0
    }
}

// sqlx Type 实现 - 存储为字符串
impl sqlx::Type<sqlx::Postgres> for Email {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <String as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for Email {
    fn encode_by_ref(&self, buf: &mut sqlx::postgres::PgArgumentBuffer) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Send + Sync>> {
        <String as sqlx::Encode<sqlx::Postgres>>::encode_by_ref(&self.0, buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for Email {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <String as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        Ok(Self::new_unchecked(s))
    }
}

impl TryFrom<String> for Email {
    type Error = TenantError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

// ============================================================
// TenantDomain
// ============================================================

/// 租户自定义域名值对象
///
/// 规则: >=2 个 label，每段字母数字+连字符，不以连字符开头/结尾，TLD 非纯数字
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TenantDomain(String);

impl TenantDomain {
    pub fn new(value: String) -> Result<Self, TenantError> {
        if value.is_empty() {
            return Err(TenantError::Validation(
                "Domain cannot be empty".to_string(),
            ));
        }

        let labels: Vec<&str> = value.split('.').collect();
        if labels.len() < 2 {
            return Err(TenantError::Validation(
                "Domain must have at least two labels (e.g. example.com)".to_string(),
            ));
        }

        for label in &labels {
            if label.is_empty() {
                return Err(TenantError::Validation(
                    "Domain contains empty label".to_string(),
                ));
            }
            if label.starts_with('-') || label.ends_with('-') {
                return Err(TenantError::Validation(
                    "Domain label cannot start or end with hyphen".to_string(),
                ));
            }
            if !label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
            {
                return Err(TenantError::Validation(
                    "Domain contains invalid characters".to_string(),
                ));
            }
        }

        if let Some(tld) = labels.last() {
            if tld.chars().all(|c| c.is_ascii_digit()) {
                return Err(TenantError::Validation(
                    "Domain TLD cannot be purely numeric".to_string(),
                ));
            }
        }

        Ok(Self(value))
    }

    /// 从已验证的数据构造（如数据库读取），跳过验证
    pub fn new_unchecked(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for TenantDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for TenantDomain {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<TenantDomain> for String {
    fn from(domain: TenantDomain) -> Self {
        domain.0
    }
}

// sqlx Type 实现 - 存储为字符串
impl sqlx::Type<sqlx::Postgres> for TenantDomain {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <String as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for TenantDomain {
    fn encode_by_ref(&self, buf: &mut sqlx::postgres::PgArgumentBuffer) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Send + Sync>> {
        <String as sqlx::Encode<sqlx::Postgres>>::encode_by_ref(&self.0, buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for TenantDomain {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <String as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        Ok(Self::new_unchecked(s))
    }
}

impl TryFrom<String> for TenantDomain {
    type Error = TenantError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}
