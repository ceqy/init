#![allow(dead_code)]
#![allow(unused_imports)]

//! sys-core Service - Number Range and Configuration Management

mod api;
mod application;
mod config;
mod domain;
mod error;
mod infrastructure;

// common 模块（解决 proto 引用问题）
mod common {
    pub mod v1 {
        tonic::include_proto!("common.v1");
    }
}

use std::sync::Arc;

use bootstrap::{Infrastructure, run_server};
use tonic_reflection::server::Builder as ReflectionBuilder;
use tracing::info;

use application::ServiceHandler;
use infrastructure::persistence::{PostgresConfigRepository, PostgresNumberRangeRepository};

/// File descriptor set for gRPC reflection
pub const FILE_DESCRIPTOR_SET: &[u8] = tonic::include_file_descriptor_set!("sys_core_descriptor");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/config");
    run_server(config_dir, |infra: Infrastructure, mut server| async move {
        info!("Initializing sys-core Service...");

        let pool = infra.postgres_pool();

        // Initialize repositories
        let number_range_repo = Arc::new(PostgresNumberRangeRepository::new(pool.clone()));
        let config_repo = Arc::new(PostgresConfigRepository::new(pool));
        info!("Repositories initialized");

        // Initialize handler
        let _handler = Arc::new(ServiceHandler::new(number_range_repo, config_repo));

        // Build reflection service
        let reflection_service = ReflectionBuilder::configure()
            .register_encoded_file_descriptor_set(FILE_DESCRIPTOR_SET)
            .build_v1()?;

        // TODO: Register gRPC service when implemented
        Ok(server.add_service(reflection_service))
    })
    .await
}
