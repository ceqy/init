#![allow(dead_code)]
// services/iam-tenant/src/domain/entities/subscription.rs

use chrono::{DateTime, Utc};
use common::AuditInfo;
use domain_core::{AggregateRoot, Entity};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::TenantId;
use crate::domain::events::SubscriptionEvent;

// ============================================================
// 聚合根定义
// ============================================================

/// 订阅聚合根 - 管理租户的计费计划和订阅周期
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    // 标识
    pub id: SubscriptionId,
    pub tenant_id: TenantId,

    // 计划信息
    pub plan_id: SubscriptionPlan,
    pub billing_cycle: BillingCycle,

    // 周期信息
    pub current_period_start: DateTime<Utc>,
    pub current_period_end: DateTime<Utc>,

    // 支付集成
    pub stripe_customer_id: Option<String>,
    pub stripe_subscription_id: Option<String>,

    // 状态
    pub status: SubscriptionStatus,

    // 取消信息
    pub cancel_at_period_end: bool,
    pub canceled_at: Option<DateTime<Utc>>,

    // 审计信息
    pub audit_info: AuditInfo,
}

impl Subscription {
    // ========================================================
    // 工厂方法
    // ========================================================

    /// 创建新订阅
    pub fn new(
        tenant_id: TenantId,
        plan_id: SubscriptionPlan,
        billing_cycle: BillingCycle,
    ) -> Result<Self, SubscriptionError> {
        let id = SubscriptionId::new();
        let now = Utc::now();

        let period_end = match billing_cycle {
            BillingCycle::Monthly => now + chrono::Duration::days(30),
            BillingCycle::Yearly => now + chrono::Duration::days(365),
        };

        Ok(Self {
            id,
            tenant_id,
            plan_id,
            billing_cycle,
            current_period_start: now,
            current_period_end: period_end,
            stripe_customer_id: None,
            stripe_subscription_id: None,
            status: SubscriptionStatus::Active,
            cancel_at_period_end: false,
            canceled_at: None,
            audit_info: AuditInfo::default(),
        })
    }

    // ========================================================
    // 业务方法
    // ========================================================

    /// 升级计划
    pub fn upgrade(&mut self, new_plan: SubscriptionPlan) -> Result<SubscriptionEvent, SubscriptionError> {
        if new_plan <= self.plan_id {
            return Err(SubscriptionError::InvalidUpgrade);
        }

        let old_plan = self.plan_id.clone();
        self.plan_id = new_plan.clone();

        Ok(SubscriptionEvent::PlanUpgraded {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            old_plan: old_plan.to_string(),
            new_plan: new_plan.to_string(),
        })
    }

    /// 降级计划
    pub fn downgrade(&mut self, new_plan: SubscriptionPlan) -> Result<SubscriptionEvent, SubscriptionError> {
        if new_plan >= self.plan_id {
            return Err(SubscriptionError::InvalidDowngrade);
        }

        let old_plan = self.plan_id.clone();
        self.plan_id = new_plan.clone();

        Ok(SubscriptionEvent::PlanDowngraded {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            old_plan: old_plan.to_string(),
            new_plan: new_plan.to_string(),
        })
    }

    /// 续订
    pub fn renew(&mut self) -> Result<SubscriptionEvent, SubscriptionError> {
        if self.status != SubscriptionStatus::Active {
            return Err(SubscriptionError::CannotRenewInactiveSubscription);
        }

        let period_duration = match self.billing_cycle {
            BillingCycle::Monthly => chrono::Duration::days(30),
            BillingCycle::Yearly => chrono::Duration::days(365),
        };

        self.current_period_start = self.current_period_end;
        self.current_period_end = self.current_period_end + period_duration;

        Ok(SubscriptionEvent::Renewed {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            new_period_end: self.current_period_end.to_rfc3339(),
        })
    }

    /// 标记支付失败
    pub fn mark_payment_failed(&mut self) -> Result<SubscriptionEvent, SubscriptionError> {
        self.status = SubscriptionStatus::PastDue;

        Ok(SubscriptionEvent::PaymentFailed {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
        })
    }

    /// 标记支付成功
    pub fn mark_payment_succeeded(&mut self) -> Result<SubscriptionEvent, SubscriptionError> {
        if self.status == SubscriptionStatus::PastDue {
            self.status = SubscriptionStatus::Active;
        }

        Ok(SubscriptionEvent::PaymentSucceeded {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
        })
    }

    /// 取消订阅
    pub fn cancel(&mut self, immediate: bool) -> Result<SubscriptionEvent, SubscriptionError> {
        if immediate {
            self.status = SubscriptionStatus::Canceled;
            self.canceled_at = Some(Utc::now());
        } else {
            self.cancel_at_period_end = true;
        }

        Ok(SubscriptionEvent::Canceled {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            immediate,
        })
    }

    /// 设置 Stripe 信息
    pub fn set_stripe_info(&mut self, customer_id: String, subscription_id: String) {
        self.stripe_customer_id = Some(customer_id);
        self.stripe_subscription_id = Some(subscription_id);
    }

    // ========================================================
    // 状态检查
    // ========================================================

    pub fn is_active(&self) -> bool {
        matches!(self.status, SubscriptionStatus::Active | SubscriptionStatus::Trial)
    }

    pub fn is_expired(&self) -> bool {
        Utc::now() > self.current_period_end
    }

    pub fn days_until_expiry(&self) -> i64 {
        (self.current_period_end - Utc::now()).num_days()
    }
}

// ============================================================
// Entity Trait 实现
// ============================================================

impl Entity for Subscription {
    type Id = SubscriptionId;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}

impl AggregateRoot for Subscription {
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
pub struct SubscriptionId(pub Uuid);

impl SubscriptionId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl Default for SubscriptionId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for SubscriptionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ============================================================
// 订阅计划枚举
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SubscriptionPlan {
    Free,
    Growth,
    Pro,
    Enterprise,
}

impl std::fmt::Display for SubscriptionPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Free => write!(f, "Free"),
            Self::Growth => write!(f, "Growth"),
            Self::Pro => write!(f, "Pro"),
            Self::Enterprise => write!(f, "Enterprise"),
        }
    }
}

impl std::str::FromStr for SubscriptionPlan {
    type Err = SubscriptionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Free" => Ok(Self::Free),
            "Growth" => Ok(Self::Growth),
            "Pro" => Ok(Self::Pro),
            "Enterprise" => Ok(Self::Enterprise),
            _ => Err(SubscriptionError::Validation(format!("Invalid plan: {}", s))),
        }
    }
}

// ============================================================
// 计费周期枚举
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BillingCycle {
    Monthly,
    Yearly,
}

impl std::fmt::Display for BillingCycle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Monthly => write!(f, "Monthly"),
            Self::Yearly => write!(f, "Yearly"),
        }
    }
}

impl std::str::FromStr for BillingCycle {
    type Err = SubscriptionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Monthly" => Ok(Self::Monthly),
            "Yearly" => Ok(Self::Yearly),
            _ => Err(SubscriptionError::Validation(format!("Invalid billing cycle: {}", s))),
        }
    }
}

// ============================================================
// 订阅状态枚举
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubscriptionStatus {
    Trial,
    Active,
    PastDue,
    Canceled,
    Expired,
}

impl std::fmt::Display for SubscriptionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Trial => write!(f, "TRIAL"),
            Self::Active => write!(f, "ACTIVE"),
            Self::PastDue => write!(f, "PAST_DUE"),
            Self::Canceled => write!(f, "CANCELLED"),
            Self::Expired => write!(f, "EXPIRED"),
        }
    }
}

// ============================================================
// 错误类型
// ============================================================

#[derive(Debug, thiserror::Error)]
pub enum SubscriptionError {
    #[error("Invalid upgrade")]
    InvalidUpgrade,

    #[error("Invalid downgrade")]
    InvalidDowngrade,

    #[error("Cannot renew inactive subscription")]
    CannotRenewInactiveSubscription,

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
    fn test_create_subscription() {
        let result = Subscription::new(
            TenantId::new(),
            SubscriptionPlan::Pro,
            BillingCycle::Monthly,
        );

        assert!(result.is_ok());
        let sub = result.unwrap();
        assert_eq!(sub.status, SubscriptionStatus::Active);
        assert!(sub.is_active());
    }

    #[test]
    fn test_upgrade_plan() {
        let mut sub = Subscription::new(
            TenantId::new(),
            SubscriptionPlan::Growth,
            BillingCycle::Monthly,
        )
        .unwrap();

        assert!(sub.upgrade(SubscriptionPlan::Pro).is_ok());
        assert_eq!(sub.plan_id, SubscriptionPlan::Pro);
    }

    #[test]
    fn test_downgrade_plan() {
        let mut sub = Subscription::new(
            TenantId::new(),
            SubscriptionPlan::Pro,
            BillingCycle::Monthly,
        )
        .unwrap();

        assert!(sub.downgrade(SubscriptionPlan::Growth).is_ok());
        assert_eq!(sub.plan_id, SubscriptionPlan::Growth);
    }

    #[test]
    fn test_payment_failure() {
        let mut sub = Subscription::new(
            TenantId::new(),
            SubscriptionPlan::Pro,
            BillingCycle::Monthly,
        )
        .unwrap();

        assert!(sub.mark_payment_failed().is_ok());
        assert_eq!(sub.status, SubscriptionStatus::PastDue);
    }
}
