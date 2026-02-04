//! 事件基础设施
//!
//! 提供事件发布和订阅功能

pub mod broadcast_event_publisher;
pub mod clickhouse_event_handler;
pub mod elasticsearch_event_handler;
pub mod event_publisher;
pub mod event_store;
pub mod event_store_repository;
pub mod kafka_event_publisher;
pub mod outbox_processor;
pub mod redis_event_publisher;

pub use broadcast_event_publisher::BroadcastEventPublisher;
pub use clickhouse_event_handler::ClickHouseEventHandler;
pub use elasticsearch_event_handler::ElasticsearchEventHandler;
pub use event_publisher::{
    EventPublisher, IamDomainEvent, InMemoryEventBus, LoggingEventPublisher, NoOpEventPublisher,
};
pub use event_store::*;
pub use event_store_repository::*;
pub use kafka_event_publisher::*;
pub use outbox_processor::*;
pub use redis_event_publisher::*;
