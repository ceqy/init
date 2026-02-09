//! Persistence implementations

mod postgres_config;
mod postgres_number_range;

pub use postgres_config::PostgresConfigRepository;
pub use postgres_number_range::PostgresNumberRangeRepository;
