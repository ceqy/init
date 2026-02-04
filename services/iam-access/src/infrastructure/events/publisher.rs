use super::domain_event::IamAccessDomainEvent;
use async_trait::async_trait;
use errors::AppResult;

/// 领域事件发布者 trait
/// 专门用于发布 IamAccessDomainEvent
#[async_trait]
pub trait DomainEventPublisher: Send + Sync {
    async fn publish(&self, event: &IamAccessDomainEvent) -> AppResult<()>;
}
