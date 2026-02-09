#![allow(dead_code)]
// services/iam-tenant/src/domain/entities/tenant.rs

use chrono::{DateTime, Utc};
use common::AuditInfo;
use domain_core::{AggregateRoot, Entity};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::events::TenantEvent;

// ============================================================
// 聚合根定义
// ============================================================

/// 租户聚合根 - SaaS 多租户系统的核心实体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tenant {
    // 标识
    pub id: TenantId,
    pub slug: String,
    pub domain: Option<String>,

    // 基本信息
    pub name: String,
    pub description: Option<String>,
    pub email: String,
    pub phone: Option<String>,

    // 层级关系
    pub parent_tenant_id: Option<TenantId>,
    pub hierarchy_level: u8,

    // 区域与隔离
    pub region_id: Uuid,
    pub isolation_level: IsolationLevel,

    // 状态机 (8个状态)
    pub status: TenantStatus,

    // 试用期
    pub trial_start_date: Option<DateTime<Utc>>,
    pub trial_end_date: Option<DateTime<Utc>>,

    // 安全配置
    pub encryption_key_id: Option<String>,
    pub ip_whitelist: Vec<String>,

    // 密码策略
    pub password_policy: PasswordPolicy,

    // 会话策略
    pub session_policy: SessionPolicy,

    // 元数据
    pub metadata: serde_json::Value,

    // 审计信息
    pub audit_info: AuditInfo,
}

impl Tenant {
    // ========================================================
    // 工厂方法
    // ========================================================

    /// 创建新租户 (自助注册流程)
    pub fn new_self_service(
        slug: String,
        name: String,
        email: String,
        region_id: Uuid,
    ) -> Result<Self, TenantError> {
        // 验证 slug
        Self::validate_slug(&slug)?;

        // 验证 email
        Self::validate_email(&email)?;

        let id = TenantId::new();

        Ok(Self {
            id,
            slug,
            domain: None,
            name,
            description: None,
            email,
            phone: None,
            parent_tenant_id: None,
            hierarchy_level: 0,
            region_id,
            isolation_level: IsolationLevel::Shared,
            status: TenantStatus::PendingVerification,
            trial_start_date: None,
            trial_end_date: None,
            encryption_key_id: None,
            ip_whitelist: Vec::new(),
            password_policy: PasswordPolicy::default(),
            session_policy: SessionPolicy::default(),
            metadata: serde_json::json!({}),
            audit_info: AuditInfo::default(),
        })
    }

    /// 创建企业租户 (管理员创建)
    pub fn new_enterprise(
        slug: String,
        name: String,
        email: String,
        region_id: Uuid,
        isolation_level: IsolationLevel,
        parent_tenant_id: Option<TenantId>,
    ) -> Result<Self, TenantError> {
        // 验证 slug
        Self::validate_slug(&slug)?;

        // 验证 email
        Self::validate_email(&email)?;

        let id = TenantId::new();

        Ok(Self {
            id,
            slug,
            domain: None,
            name,
            description: None,
            email,
            phone: None,
            parent_tenant_id,
            hierarchy_level: 0, // 将在验证父租户后设置
            region_id,
            isolation_level,
            status: TenantStatus::PendingVerification,
            trial_start_date: None,
            trial_end_date: None,
            encryption_key_id: None,
            ip_whitelist: Vec::new(),
            password_policy: PasswordPolicy::default(),
            session_policy: SessionPolicy::default(),
            metadata: serde_json::json!({}),
            audit_info: AuditInfo::default(),
        })
    }

    // ========================================================
    // 状态转换方法 (状态机)
    // ========================================================

    /// 激活租户 (从 PENDING_VERIFICATION 或 TRIAL)
    pub fn activate(&mut self) -> Result<TenantEvent, TenantError> {
        match self.status {
            TenantStatus::PendingVerification | TenantStatus::Trial => {
                let old_status = self.status.clone();
                self.status = TenantStatus::Active;
                Ok(TenantEvent::Activated {
                    id: self.id.to_string(),
                    slug: self.slug.clone(),
                    name: self.name.clone(),
                    old_status: old_status.to_string(),
                })
            }
            _ => Err(TenantError::InvalidStatusTransition {
                current: self.status.clone(),
                target: TenantStatus::Active,
            }),
        }
    }

    /// 开始试用期
    pub fn start_trial(&mut self, trial_days: i64) -> Result<TenantEvent, TenantError> {
        if self.status != TenantStatus::PendingVerification {
            return Err(TenantError::InvalidStatusTransition {
                current: self.status.clone(),
                target: TenantStatus::Trial,
            });
        }

        let now = Utc::now();
        self.status = TenantStatus::Trial;
        self.trial_start_date = Some(now);
        self.trial_end_date = Some(now + chrono::Duration::days(trial_days));

        Ok(TenantEvent::TrialStarted {
            id: self.id.to_string(),
            slug: self.slug.clone(),
            trial_end_date: self.trial_end_date.unwrap().to_rfc3339(),
        })
    }

    /// 暂停租户
    pub fn suspend(&mut self, reason: String) -> Result<TenantEvent, TenantError> {
        if self.status == TenantStatus::Deleted || self.status == TenantStatus::Archived {
            return Err(TenantError::InvalidStatusTransition {
                current: self.status.clone(),
                target: TenantStatus::Suspended,
            });
        }

        let old_status = self.status.clone();
        self.status = TenantStatus::Suspended;

        Ok(TenantEvent::Suspended {
            id: self.id.to_string(),
            slug: self.slug.clone(),
            reason,
            old_status: old_status.to_string(),
        })
    }

    /// 恢复租户
    pub fn resume(&mut self) -> Result<TenantEvent, TenantError> {
        if self.status != TenantStatus::Suspended {
            return Err(TenantError::InvalidStatusTransition {
                current: self.status.clone(),
                target: TenantStatus::Active,
            });
        }

        self.status = TenantStatus::Active;

        Ok(TenantEvent::Resumed {
            id: self.id.to_string(),
            slug: self.slug.clone(),
        })
    }

    /// 标记支付逾期
    pub fn mark_payment_overdue(&mut self) -> Result<TenantEvent, TenantError> {
        if self.status != TenantStatus::Active {
            return Err(TenantError::InvalidStatusTransition {
                current: self.status.clone(),
                target: TenantStatus::PaymentOverdue,
            });
        }

        self.status = TenantStatus::PaymentOverdue;

        Ok(TenantEvent::PaymentOverdue {
            id: self.id.to_string(),
            slug: self.slug.clone(),
        })
    }

    /// 开始下线流程
    pub fn start_offboarding(&mut self) -> Result<TenantEvent, TenantError> {
        if self.status == TenantStatus::Deleted || self.status == TenantStatus::Archived {
            return Err(TenantError::InvalidStatusTransition {
                current: self.status.clone(),
                target: TenantStatus::Offboarding,
            });
        }

        let old_status = self.status.clone();
        self.status = TenantStatus::Offboarding;

        Ok(TenantEvent::OffboardingStarted {
            id: self.id.to_string(),
            slug: self.slug.clone(),
            old_status: old_status.to_string(),
        })
    }

    /// 归档租户
    pub fn archive(&mut self) -> Result<TenantEvent, TenantError> {
        if self.status != TenantStatus::Offboarding {
            return Err(TenantError::InvalidStatusTransition {
                current: self.status.clone(),
                target: TenantStatus::Archived,
            });
        }

        self.status = TenantStatus::Archived;

        Ok(TenantEvent::Archived {
            id: self.id.to_string(),
            slug: self.slug.clone(),
        })
    }

    /// 删除租户
    pub fn delete(&mut self) -> Result<TenantEvent, TenantError> {
        if self.status != TenantStatus::Archived {
            return Err(TenantError::InvalidStatusTransition {
                current: self.status.clone(),
                target: TenantStatus::Deleted,
            });
        }

        self.status = TenantStatus::Deleted;

        Ok(TenantEvent::Deleted {
            id: self.id.to_string(),
            slug: self.slug.clone(),
        })
    }

    // ========================================================
    // 业务方法
    // ========================================================

    /// 更新基本信息
    pub fn update_info(
        &mut self,
        name: Option<String>,
        description: Option<String>,
        phone: Option<String>,
    ) -> Result<TenantEvent, TenantError> {
        if let Some(n) = name {
            if n.trim().is_empty() {
                return Err(TenantError::Validation("Name cannot be empty".to_string()));
            }
            self.name = n;
        }

        if let Some(d) = description {
            self.description = Some(d);
        }

        if let Some(p) = phone {
            self.phone = Some(p);
        }

        Ok(TenantEvent::Updated {
            id: self.id.to_string(),
            slug: self.slug.clone(),
        })
    }

    /// 设置自定义域名
    pub fn set_custom_domain(&mut self, domain: String) -> Result<TenantEvent, TenantError> {
        // 验证域名格式: 至少有一个点，每段只含字母数字和连字符，不以连字符开头或结尾
        if domain.is_empty() {
            return Err(TenantError::Validation("Domain cannot be empty".to_string()));
        }

        let labels: Vec<&str> = domain.split('.').collect();
        if labels.len() < 2 {
            return Err(TenantError::Validation("Domain must have at least two labels (e.g. example.com)".to_string()));
        }

        for label in &labels {
            if label.is_empty() {
                return Err(TenantError::Validation("Domain contains empty label".to_string()));
            }
            if label.starts_with('-') || label.ends_with('-') {
                return Err(TenantError::Validation("Domain label cannot start or end with hyphen".to_string()));
            }
            if !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                return Err(TenantError::Validation("Domain contains invalid characters".to_string()));
            }
        }

        // TLD 不能是纯数字
        if let Some(tld) = labels.last() {
            if tld.chars().all(|c| c.is_ascii_digit()) {
                return Err(TenantError::Validation("Domain TLD cannot be purely numeric".to_string()));
            }
        }

        self.domain = Some(domain.clone());

        Ok(TenantEvent::DomainUpdated {
            id: self.id.to_string(),
            slug: self.slug.clone(),
            domain,
        })
    }

    /// 设置层级级别
    pub fn set_hierarchy_level(&mut self, level: u8) -> Result<(), TenantError> {
        if level > 5 {
            return Err(TenantError::BusinessRule(
                "Hierarchy level cannot exceed 5".to_string(),
            ));
        }
        self.hierarchy_level = level;
        Ok(())
    }

    /// 更新密码策略
    pub fn update_password_policy(&mut self, policy: PasswordPolicy) -> Result<(), TenantError> {
        if policy.min_length < 6 || policy.min_length > 128 {
            return Err(TenantError::Validation(
                "Password min length must be between 6 and 128".to_string(),
            ));
        }
        self.password_policy = policy;
        Ok(())
    }

    /// 更新会话策略
    pub fn update_session_policy(&mut self, policy: SessionPolicy) -> Result<(), TenantError> {
        if policy.timeout_minutes < 5 || policy.timeout_minutes > 1440 {
            return Err(TenantError::Validation(
                "Session timeout must be between 5 and 1440 minutes".to_string(),
            ));
        }
        self.session_policy = policy;
        Ok(())
    }

    /// 添加 IP 白名单
    pub fn add_ip_whitelist(&mut self, cidr: String) -> Result<(), TenantError> {
        // 验证 CIDR 格式: IP/prefix 或纯 IP
        let (ip_str, prefix_opt) = if let Some((ip, prefix)) = cidr.split_once('/') {
            (ip, Some(prefix))
        } else {
            (cidr.as_str(), None)
        };

        // 验证 IP 地址格式 (IPv4)
        let octets: Vec<&str> = ip_str.split('.').collect();
        if octets.len() != 4 {
            return Err(TenantError::Validation(format!("Invalid CIDR: '{}' is not a valid IPv4 address", ip_str)));
        }
        for octet in &octets {
            match octet.parse::<u16>() {
                Ok(n) if n <= 255 => {}
                _ => return Err(TenantError::Validation(format!("Invalid CIDR: '{}' contains invalid octet", ip_str))),
            }
        }

        // 验证前缀长度
        if let Some(prefix) = prefix_opt {
            match prefix.parse::<u8>() {
                Ok(n) if n <= 32 => {}
                _ => return Err(TenantError::Validation(format!("Invalid CIDR prefix length: '{}' (must be 0-32)", prefix))),
            }
        }

        if !self.ip_whitelist.contains(&cidr) {
            self.ip_whitelist.push(cidr);
        }
        Ok(())
    }

    /// 迁移区域
    pub fn migrate_region(&mut self, new_region_id: Uuid) -> Result<TenantEvent, TenantError> {
        let old_region_id = self.region_id;
        self.region_id = new_region_id;

        Ok(TenantEvent::RegionMigrated {
            id: self.id.to_string(),
            slug: self.slug.clone(),
            old_region_id: old_region_id.to_string(),
            new_region_id: new_region_id.to_string(),
        })
    }

    // ========================================================
    // 验证方法
    // ========================================================

    fn validate_slug(slug: &str) -> Result<(), TenantError> {
        if slug.is_empty() {
            return Err(TenantError::Validation("Slug cannot be empty".to_string()));
        }

        if slug.len() < 3 || slug.len() > 100 {
            return Err(TenantError::Validation(
                "Slug must be between 3 and 100 characters".to_string(),
            ));
        }

        // Slug 只能包含小写字母、数字和连字符
        if !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(TenantError::Validation(
                "Slug can only contain lowercase letters, numbers, and hyphens".to_string(),
            ));
        }

        // 不能以连字符开头或结尾
        if slug.starts_with('-') || slug.ends_with('-') {
            return Err(TenantError::Validation(
                "Slug cannot start or end with a hyphen".to_string(),
            ));
        }

        Ok(())
    }

    fn validate_email(email: &str) -> Result<(), TenantError> {
        if email.is_empty() {
            return Err(TenantError::Validation("Email cannot be empty".to_string()));
        }

        // 基本格式: local@domain.tld
        let parts: Vec<&str> = email.splitn(2, '@').collect();
        if parts.len() != 2 {
            return Err(TenantError::Validation("Invalid email format: missing @".to_string()));
        }

        let (local, domain) = (parts[0], parts[1]);

        if local.is_empty() {
            return Err(TenantError::Validation("Invalid email format: empty local part".to_string()));
        }

        if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
            return Err(TenantError::Validation("Invalid email format: invalid domain".to_string()));
        }

        // 域名部分只允许字母、数字、连字符和点
        if !domain.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.') {
            return Err(TenantError::Validation("Invalid email format: domain contains invalid characters".to_string()));
        }

        Ok(())
    }

    // ========================================================
    // 状态检查
    // ========================================================

    pub fn is_active(&self) -> bool {
        self.status == TenantStatus::Active
    }

    pub fn is_suspended(&self) -> bool {
        self.status == TenantStatus::Suspended
    }

    pub fn is_trial(&self) -> bool {
        self.status == TenantStatus::Trial
    }

    pub fn is_deleted(&self) -> bool {
        self.status == TenantStatus::Deleted
    }

    pub fn can_access(&self) -> bool {
        matches!(
            self.status,
            TenantStatus::Active | TenantStatus::Trial | TenantStatus::PaymentOverdue
        )
    }
}

// ============================================================
// Entity Trait 实现
// ============================================================

impl Entity for Tenant {
    type Id = TenantId;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}

impl AggregateRoot for Tenant {
    fn audit_info(&self) -> &AuditInfo {
        &self.audit_info
    }

    fn audit_info_mut(&mut self) -> &mut AuditInfo {
        &mut self.audit_info
    }
}

// ============================================================
// 实体 ID
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TenantId(pub Uuid);

impl TenantId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl Default for TenantId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TenantId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for TenantId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

// ============================================================
// 状态枚举 (8个状态)
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TenantStatus {
    PendingVerification, // 待验证
    Trial,               // 试用中
    Active,              // 激活
    PaymentOverdue,      // 支付逾期
    Suspended,           // 暂停
    Offboarding,         // 下线中
    Archived,            // 已归档
    Deleted,             // 已删除
}

impl Default for TenantStatus {
    fn default() -> Self {
        Self::PendingVerification
    }
}

impl std::fmt::Display for TenantStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PendingVerification => write!(f, "PENDING_VERIFICATION"),
            Self::Trial => write!(f, "TRIAL"),
            Self::Active => write!(f, "ACTIVE"),
            Self::PaymentOverdue => write!(f, "PAYMENT_OVERDUE"),
            Self::Suspended => write!(f, "SUSPENDED"),
            Self::Offboarding => write!(f, "OFFBOARDING"),
            Self::Archived => write!(f, "ARCHIVED"),
            Self::Deleted => write!(f, "DELETED"),
        }
    }
}

impl std::str::FromStr for TenantStatus {
    type Err = TenantError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PENDING_VERIFICATION" => Ok(Self::PendingVerification),
            "TRIAL" => Ok(Self::Trial),
            "ACTIVE" => Ok(Self::Active),
            "PAYMENT_OVERDUE" => Ok(Self::PaymentOverdue),
            "SUSPENDED" => Ok(Self::Suspended),
            "OFFBOARDING" => Ok(Self::Offboarding),
            "ARCHIVED" => Ok(Self::Archived),
            "DELETED" => Ok(Self::Deleted),
            _ => Err(TenantError::Validation(format!("Invalid status: {}", s))),
        }
    }
}

// ============================================================
// 隔离级别枚举
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IsolationLevel {
    Shared,            // 共享数据库
    DedicatedSchema,   // 独立 Schema
    DedicatedInstance, // 独立实例
}

impl Default for IsolationLevel {
    fn default() -> Self {
        Self::Shared
    }
}

impl std::fmt::Display for IsolationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Shared => write!(f, "SHARED"),
            Self::DedicatedSchema => write!(f, "DEDICATED_SCHEMA"),
            Self::DedicatedInstance => write!(f, "DEDICATED_INSTANCE"),
        }
    }
}

impl std::str::FromStr for IsolationLevel {
    type Err = TenantError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "SHARED" => Ok(Self::Shared),
            "DEDICATED_SCHEMA" => Ok(Self::DedicatedSchema),
            "DEDICATED_INSTANCE" => Ok(Self::DedicatedInstance),
            _ => Err(TenantError::Validation(format!(
                "Invalid isolation level: {}",
                s
            ))),
        }
    }
}

// ============================================================
// 密码策略
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordPolicy {
    pub min_length: u8,
    pub require_uppercase: bool,
    pub require_lowercase: bool,
    pub require_numbers: bool,
    pub require_special: bool,
    pub expiry_days: u16,
}

impl Default for PasswordPolicy {
    fn default() -> Self {
        Self {
            min_length: 8,
            require_uppercase: true,
            require_lowercase: true,
            require_numbers: true,
            require_special: false,
            expiry_days: 90,
        }
    }
}

// ============================================================
// 会话策略
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionPolicy {
    pub timeout_minutes: u16,
    pub max_concurrent_sessions: u8,
}

impl Default for SessionPolicy {
    fn default() -> Self {
        Self {
            timeout_minutes: 30,
            max_concurrent_sessions: 5,
        }
    }
}

// ============================================================
// 错误类型
// ============================================================

#[derive(Debug, thiserror::Error)]
pub enum TenantError {
    #[error("Invalid status transition: current is {current:?}, target is {target:?}")]
    InvalidStatusTransition {
        current: TenantStatus,
        target: TenantStatus,
    },

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Business rule violation: {0}")]
    BusinessRule(String),

    #[error("Tenant not found: {0}")]
    NotFound(String),

    #[error("Slug already exists: {0}")]
    SlugAlreadyExists(String),

    #[error("Domain already exists: {0}")]
    DomainAlreadyExists(String),
}

// ============================================================
// 单元测试
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_tenant_self_service() {
        let result = Tenant::new_self_service(
            "acme-corp".to_string(),
            "Acme Corporation".to_string(),
            "admin@acme.com".to_string(),
            Uuid::new_v4(),
        );

        assert!(result.is_ok());
        let tenant = result.unwrap();
        assert_eq!(tenant.status, TenantStatus::PendingVerification);
        assert_eq!(tenant.slug, "acme-corp");
        assert_eq!(tenant.hierarchy_level, 0);
    }

    #[test]
    fn test_validate_slug() {
        assert!(Tenant::validate_slug("valid-slug-123").is_ok());
        assert!(Tenant::validate_slug("ab").is_err()); // Too short
        assert!(Tenant::validate_slug("Invalid-Slug").is_err()); // Uppercase
        assert!(Tenant::validate_slug("-invalid").is_err()); // Starts with hyphen
        assert!(Tenant::validate_slug("invalid-").is_err()); // Ends with hyphen
    }

    #[test]
    fn test_tenant_status_transitions() {
        let mut tenant = Tenant::new_self_service(
            "test-tenant".to_string(),
            "Test Tenant".to_string(),
            "test@example.com".to_string(),
            Uuid::new_v4(),
        )
        .unwrap();

        // Start trial
        assert!(tenant.start_trial(14).is_ok());
        assert_eq!(tenant.status, TenantStatus::Trial);

        // Activate
        assert!(tenant.activate().is_ok());
        assert_eq!(tenant.status, TenantStatus::Active);

        // Suspend
        assert!(tenant.suspend("Payment failed".to_string()).is_ok());
        assert_eq!(tenant.status, TenantStatus::Suspended);

        // Resume
        assert!(tenant.resume().is_ok());
        assert_eq!(tenant.status, TenantStatus::Active);
    }

    #[test]
    fn test_hierarchy_level_validation() {
        let mut tenant = Tenant::new_self_service(
            "test".to_string(),
            "Test".to_string(),
            "test@example.com".to_string(),
            Uuid::new_v4(),
        )
        .unwrap();

        assert!(tenant.set_hierarchy_level(5).is_ok());
        assert!(tenant.set_hierarchy_level(6).is_err());
    }

    #[test]
    fn test_password_policy_validation() {
        let mut tenant = Tenant::new_self_service(
            "test".to_string(),
            "Test".to_string(),
            "test@example.com".to_string(),
            Uuid::new_v4(),
        )
        .unwrap();

        let valid_policy = PasswordPolicy {
            min_length: 10,
            require_uppercase: true,
            require_lowercase: true,
            require_numbers: true,
            require_special: true,
            expiry_days: 60,
        };

        assert!(tenant.update_password_policy(valid_policy).is_ok());

        let invalid_policy = PasswordPolicy {
            min_length: 5, // Too short
            ..Default::default()
        };

        assert!(tenant.update_password_policy(invalid_policy).is_err());
    }
}
