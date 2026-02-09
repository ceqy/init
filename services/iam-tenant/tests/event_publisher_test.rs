//! 事件发布器测试

use iam_tenant::domain::events::{SubscriptionEvent, TenantEvent};
use iam_tenant::infrastructure::events::{
    EventPublisher, InMemoryEventBus, LoggingEventPublisher, NoOpEventPublisher, TenantDomainEvent,
};

fn create_test_event() -> TenantDomainEvent {
    TenantDomainEvent::Tenant(TenantEvent::Created {
        id: "t-1".to_string(),
        slug: "test-tenant".to_string(),
        name: "Test Tenant".to_string(),
        email: "test@example.com".to_string(),
        region_id: "us-east-1".to_string(),
    })
}

#[tokio::test]
async fn test_in_memory_publish() {
    let bus = InMemoryEventBus::new();

    bus.publish(create_test_event()).await;

    let events = bus.get_events().await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_type(), "TenantCreated");
}

#[tokio::test]
async fn test_in_memory_publish_all() {
    let bus = InMemoryEventBus::new();

    let events = vec![
        create_test_event(),
        TenantDomainEvent::Subscription(SubscriptionEvent::Created {
            id: "s-1".to_string(),
            tenant_id: "t-1".to_string(),
            plan_id: "Pro".to_string(),
        }),
        TenantDomainEvent::Tenant(TenantEvent::Suspended {
            id: "t-2".to_string(),
            slug: "other".to_string(),
            reason: "test".to_string(),
            old_status: "ACTIVE".to_string(),
        }),
    ];

    bus.publish_all(events).await;

    let stored = bus.get_events().await;
    assert_eq!(stored.len(), 3);
}

#[tokio::test]
async fn test_in_memory_clear() {
    let bus = InMemoryEventBus::new();

    bus.publish(create_test_event()).await;
    bus.publish(create_test_event()).await;
    assert_eq!(bus.get_events().await.len(), 2);

    bus.clear().await;
    assert_eq!(bus.get_events().await.len(), 0);
}

#[tokio::test]
async fn test_in_memory_default() {
    let bus = InMemoryEventBus::default();

    bus.publish(create_test_event()).await;

    let events = bus.get_events().await;
    assert_eq!(events.len(), 1);
}

#[tokio::test]
async fn test_logging_publisher() {
    let publisher = LoggingEventPublisher;
    publisher.publish(create_test_event()).await;
    // Should not panic
}

#[tokio::test]
async fn test_noop_publisher() {
    let publisher = NoOpEventPublisher;
    publisher.publish(create_test_event()).await;
    // Should not panic
}
