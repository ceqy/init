// services/iam-tenant/src/domain/entities/tenant_quota.rs

use chrono::{DateTime, Utc};
use common::AuditInfo;
use domain_core::{AggregateRoot, Entity};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::TenantId;
use crate::domain::events::QuotaEvent;

// ============================================================
// 聚合根定义
// ============================================================

/// 租户配额聚合根 - 管理资源限制和使用量
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantQuota {
    // 标识
    pub id: TenantQuotaId,
    pub tenant_id: TenantId,
    pub quota_key: String,

    // 配额限制
    pub limit_value: i64,
    pub current_usage: i64,

    // 重置策略
    pub reset_period: Option<ResetPeriod>,
    pub last_reset_at: Option<DateTime<Utc>>,

    // 审计信息
    pub audit_info: AuditInfo,
}

impl TenantQuota {
    // ========================================================
    // 工厂方法
    // ========================================================

    /// 创建新配额
    pub fn new(
        tenant_id: TenantId,
        quota_key: String,
        limit_value: i64,
        reset_period: Option<ResetPeriod>,
    ) -> Result<Self, QuotaError> {
        if limit_value < 0 {
            return Err(QuotaError::Validation("Limit value cannot be negative".to_string()));
        }

        let id = TenantQuotaId::new();

        Ok(Self {
            id,
            tenant_id,
            quota_key,
            limit_value,
            current_usage: 0,
            reset_period,
            last_reset_at: None,
            audit_info: AuditInfo::default(),
        })
    }

    // ========================================================
    // 业务方法
    // ========================================================

    /// 增加使用量
    pub fn increment(&mut self, amount: i64) -> Result<QuotaEvent, QuotaError> {
        if amount < 0 {
            return Err(QuotaError::Validation("Amount cannot be negative".to_string()));
        }

        self.current_usage += amount;

        // 检查是否超出配额
        if self.current_usage > self.limit_value {
            return Ok(QuotaEvent::Exceeded {
                id: self.id.to_string(),
                tenant_id: self.tenant_id.to_string(),
                quota_key: self.quota_key.clone(),
                limit: self.limit_value,
                usage: self.current_usage,
            });
        }

        // 检查警告阈值 (80%)
        let warning_threshold = (self.limit_value as f64 * 0.8) as i64;
        if self.current_usage >= warning_threshold && self.current_usage - amount < warning_threshold {
            return Ok(QuotaEvent::Warning {
                id: self.id.to_string(),
                tenant_id: self.tenant_id.to_string(),
                quota_key: self.quota_key.clone(),
                limit: self.limit_value,
                usage: self.current_usage,
                threshold: 80,
            });
        }

        // 检查严重阈值 (90%)
        let critical_threshold = (self.limit_value as f64 * 0.9) as i64;
        if self.current_usage >= critical_threshold && self.current_usage - amount < critical_threshold {
            return Ok(QuotaEvent::Critical {
                id: self.id.to_string(),
                tenant_id: self.tenant_id.to_string(),
                quota_key: self.quota_key.clone(),
                limit: self.limit_value,
                usage: self.current_usage,
                threshold: 90,
            });
        }

        Ok(QuotaEvent::Updated {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            quota_key: self.quota_key.clone(),
            usage: self.current_usage,
        })
    }

    /// 减少使用量
    pub fn decrement(&mut self, amount: i64) -> Result<QuotaEvent, QuotaError> {
        if amount < 0 {
            return Err(QuotaError::Validation("Amount cannot be negative".to_string()));
        }

        self.current_usage = (self.current_usage - amount).max(0);

        Ok(QuotaEvent::Updated {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            quota_key: self.quota_key.clone(),
            usage: self.current_usage,
        })
    }

    /// 重置使用量
    pub fn reset(&mut self) -> Result<QuotaEvent, QuotaError> {
        self.current_usage = 0;
        self.last_reset_at = Some(Utc::now());

        Ok(QuotaEvent::Reset {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            quota_key: self.quota_key.clone(),
        })
    }

    /// 更新限制
    pub fn update_limit(&mut self, new_limit: i64) -> Result<QuotaEvent, QuotaError> {
        if new_limit < 0 {
            return Err(QuotaError::Validation("Limit cannot be negative".to_string()));
        }

        let old_limit = self.limit_value;
        self.limit_value = new_limit;

        Ok(QuotaEvent::LimitUpdated {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            quota_key: self.quota_key.clone(),
            old_limit,
            new_limit,
        })
    }

    /// 检查是否需要重置
    pub fn should_reset(&self) -> bool {
        if let Some(period) = &self.reset_period {
            if let Some(last_reset) = self.last_reset_at {
                let now = Utc::now();
                match period {
                    ResetPeriod::Daily => (now - last_reset).num_days() >= 1,
                    ResetPeriod::Weekly => (now - last_reset).num_weeks() >= 1,
                    ResetPeriod::Monthly => (now - last_reset).num_days() >= 30,
                }
            } else {
                true // 从未重置过
            }
        } else {
            false // 无重置策略
        }
    }

    // ========================================================
    // 状态检查
    // ========================================================

    pub fn is_exceeded(&self) -> bool {
        self.current_usage > self.limit_value
    }

    pub fn available(&self) -> i64 {
        (self.limit_value - self.current_usage).max(0)
    }

    pub fn usage_percentage(&self) -> f64 {
        if self.limit_value == 0 {
            0.0
        } else {
            (self.current_usage as f64 / self.limit_value as f64) * 100.0
        }
    }

    /// 检查是否可以消费指定数量
    pub fn can_consume(&self, amount: i64) -> bool {
        self.current_usage + amount <= self.limit_value
    }
}

// ============================================================
// Entity Trait 实现
// ============================================================

impl Entity for TenantQuota {
    type Id = TenantQuotaId;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}

impl AggregateRoot for TenantQuota {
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
pub struct TenantQuotaId(pub Uuid);

impl TenantQuotaId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl Default for TenantQuotaId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TenantQuotaId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ============================================================
// 重置周期枚举
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResetPeriod {
    Daily,
    Weekly,
    Monthly,
}

impl std::fmt::Display for ResetPeriod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Daily => write!(f, "Daily"),
            Self::Weekly => write!(f, "Weekly"),
            Self::Monthly => write!(f, "Monthly"),
        }
    }
}

// ============================================================
// 错误类型
// ============================================================

#[derive(Debug, thiserror::Error)]
pub enum QuotaError {
    #[error("Quota exceeded: {quota_key} (limit: {limit}, usage: {usage})")]
    Exceeded {
        quota_key: String,
        limit: i64,
        usage: i64,
    },

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Business rule violation: {0}")]
    BusinessRule(String),
}

// ============================================================
// 单元测试
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_quota() {
        let result = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            None,
        );

        assert!(result.is_ok());
        let quota = result.unwrap();
        assert_eq!(quota.limit_value, 100);
        assert_eq!(quota.current_usage, 0);
    }

    #[test]
    fn test_increment_usage() {
        let mut quota = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            None,
        )
        .unwrap();

        assert!(quota.increment(50).is_ok());
        assert_eq!(quota.current_usage, 50);
        assert_eq!(quota.available(), 50);
    }

    #[test]
    fn test_quota_exceeded() {
        let mut quota = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            None,
        )
        .unwrap();

        let result = quota.increment(150);
        assert!(result.is_ok());
        assert!(quota.is_exceeded());
    }

    #[test]
    fn test_quota_warning() {
        let mut quota = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            None,
        )
        .unwrap();

        let result = quota.increment(85);
        assert!(result.is_ok());
        assert_eq!(quota.usage_percentage(), 85.0);
    }

    #[test]
    fn test_reset_quota() {
        let mut quota = TenantQuota::new(
            TenantId::new(),
            "api_calls".to_string(),
            1000,
            Some(ResetPeriod::Daily),
        )
        .unwrap();

        quota.increment(500).unwrap();
        assert_eq!(quota.current_usage, 500);

        quota.reset().unwrap();
        assert_eq!(quota.current_usage, 0);
        assert!(quota.last_reset_at.is_some());
    }

    #[test]
    fn test_update_limit() {
        let mut quota = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            None,
        )
        .unwrap();

        let event = quota.update_limit(200).unwrap();
        assert_eq!(quota.limit_value, 200);
        match event {
            QuotaEvent::LimitUpdated { old_limit, new_limit, .. } => {
                assert_eq!(old_limit, 100);
                assert_eq!(new_limit, 200);
            }
            _ => panic!("Expected LimitUpdated event"),
        }
    }

    #[test]
    fn test_update_limit_negative_fails() {
        let mut quota = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            None,
        )
        .unwrap();

        assert!(quota.update_limit(-1).is_err());
    }

    #[test]
    fn test_should_reset_no_period() {
        let quota = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            None,
        )
        .unwrap();

        // No reset period → should not reset
        assert!(!quota.should_reset());
    }

    #[test]
    fn test_should_reset_never_reset_before() {
        let quota = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            Some(ResetPeriod::Daily),
        )
        .unwrap();

        // Has period but never reset → should reset
        assert!(quota.should_reset());
    }

    #[test]
    fn test_should_reset_after_reset() {
        let mut quota = TenantQuota::new(
            TenantId::new(),
            "max_users".to_string(),
            100,
            Some(ResetPeriod::Daily),
        )
        .unwrap();

        quota.increment(50).unwrap();
        quota.reset().unwrap();

        // Just reset → should not need reset yet
        assert!(!quota.should_reset());
    }
}
