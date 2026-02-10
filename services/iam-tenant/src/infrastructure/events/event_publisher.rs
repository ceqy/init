//! 事件发布器
//!
//! 提供租户领域事件的发布功能

use async_trait::async_trait;
use event_core::DomainEvent;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::domain::events::{
    FeatureFlagEvent, QuotaEvent, SubscriptionEvent, TenantConfigEvent, TenantEvent,
};

/// 租户领域事件枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TenantDomainEvent {
    Tenant(TenantEvent),
    Subscription(SubscriptionEvent),
    Quota(QuotaEvent),
    FeatureFlag(FeatureFlagEvent),
    Config(TenantConfigEvent),
}

impl TenantDomainEvent {
    pub fn event_type(&self) -> &'static str {
        match self {
            Self::Tenant(e) => e.event_type(),
            Self::Subscription(e) => e.event_type(),
            Self::Quota(e) => e.event_type(),
            Self::FeatureFlag(e) => e.event_type(),
            Self::Config(e) => e.event_type(),
        }
    }

    pub fn aggregate_type(&self) -> &'static str {
        match self {
            Self::Tenant(e) => e.aggregate_type(),
            Self::Subscription(e) => e.aggregate_type(),
            Self::Quota(e) => e.aggregate_type(),
            Self::FeatureFlag(e) => e.aggregate_type(),
            Self::Config(e) => e.aggregate_type(),
        }
    }

    pub fn aggregate_id(&self) -> String {
        match self {
            Self::Tenant(e) => e.aggregate_id(),
            Self::Subscription(e) => e.aggregate_id(),
            Self::Quota(e) => e.aggregate_id(),
            Self::FeatureFlag(e) => e.aggregate_id(),
            Self::Config(e) => e.aggregate_id(),
        }
    }
}

impl From<TenantEvent> for TenantDomainEvent {
    fn from(event: TenantEvent) -> Self {
        Self::Tenant(event)
    }
}

impl From<SubscriptionEvent> for TenantDomainEvent {
    fn from(event: SubscriptionEvent) -> Self {
        Self::Subscription(event)
    }
}

impl From<QuotaEvent> for TenantDomainEvent {
    fn from(event: QuotaEvent) -> Self {
        Self::Quota(event)
    }
}

impl From<FeatureFlagEvent> for TenantDomainEvent {
    fn from(event: FeatureFlagEvent) -> Self {
        Self::FeatureFlag(event)
    }
}

impl From<TenantConfigEvent> for TenantDomainEvent {
    fn from(event: TenantConfigEvent) -> Self {
        Self::Config(event)
    }
}

/// 事件发布器 trait
#[async_trait]
pub trait EventPublisher: Send + Sync {
    /// 发布单个事件
    async fn publish(&self, event: TenantDomainEvent);

    /// 批量发布事件
    #[allow(dead_code)]
    async fn publish_all(&self, events: Vec<TenantDomainEvent>) {
        for event in events {
            self.publish(event).await;
        }
    }
}

/// 内存事件总线实现（用于测试）
#[allow(dead_code)]
pub struct InMemoryEventBus {
    events: Arc<RwLock<Vec<TenantDomainEvent>>>,
}

#[allow(dead_code)]
impl InMemoryEventBus {
    pub fn new() -> Self {
        Self {
            events: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// 获取所有发布的事件（用于测试）
    pub async fn get_events(&self) -> Vec<TenantDomainEvent> {
        self.events.read().await.clone()
    }

    /// 清空事件（用于测试）
    pub async fn clear(&self) {
        self.events.write().await.clear();
    }
}

impl Default for InMemoryEventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl EventPublisher for InMemoryEventBus {
    async fn publish(&self, event: TenantDomainEvent) {
        tracing::info!(
            event_type = event.event_type(),
            aggregate_type = event.aggregate_type(),
            aggregate_id = %event.aggregate_id(),
            "Domain event published"
        );
        self.events.write().await.push(event);
    }
}

/// NoOp 事件发布器（用于禁用事件发布）
#[allow(dead_code)]
pub struct NoOpEventPublisher;

#[async_trait]
impl EventPublisher for NoOpEventPublisher {
    async fn publish(&self, _event: TenantDomainEvent) {}
}

/// 日志事件发布器（仅记录日志）
pub struct LoggingEventPublisher;

#[async_trait]
impl EventPublisher for LoggingEventPublisher {
    async fn publish(&self, event: TenantDomainEvent) {
        tracing::info!(
            event_type = event.event_type(),
            aggregate_type = event.aggregate_type(),
            aggregate_id = %event.aggregate_id(),
            "Domain event: {}",
            event.event_type()
        );
    }
}
