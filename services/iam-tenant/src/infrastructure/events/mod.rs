//! 事件基础设施
//!
//! 提供事件发布功能

pub mod broadcast_event_publisher;
pub mod event_publisher;
pub mod event_store;
pub mod event_store_repository;
pub mod kafka_event_publisher;
pub mod outbox_processor;

pub use broadcast_event_publisher::BroadcastEventPublisher;
#[allow(unused_imports)]
pub use event_publisher::{
    EventPublisher, InMemoryEventBus, LoggingEventPublisher, NoOpEventPublisher, TenantDomainEvent,
};
pub use event_store::PostgresEventStore;
#[allow(unused_imports)]
pub use event_store_repository::{
    EventQuery, EventStoreRepository, PostgresEventStoreRepository, StoredEvent,
};
pub use kafka_event_publisher::KafkaEventPublisher;
pub use outbox_processor::{OutboxProcessor, OutboxProcessorConfig};
