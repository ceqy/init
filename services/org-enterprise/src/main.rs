#![allow(dead_code)]
#![allow(unused_imports)]

//! org-enterprise Service - Enterprise Organization Management

mod api;
mod application;
mod config;
mod domain;
mod error;
mod infrastructure;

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
use infrastructure::persistence::PostgresRepository;

pub const FILE_DESCRIPTOR_SET: &[u8] = tonic::include_file_descriptor_set!("org_enterprise_descriptor");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/config");
    run_server(config_dir, |infra: Infrastructure, mut server| async move {
        info!("Initializing org-enterprise Service...");

        let pool = infra.postgres_pool();
        let repo = Arc::new(PostgresRepository::new(pool));
        info!("Repository initialized");

        let _handler = Arc::new(ServiceHandler::new(repo));

        let reflection_service = ReflectionBuilder::configure()
            .register_encoded_file_descriptor_set(FILE_DESCRIPTOR_SET)
            .build_v1()?;

        Ok(server.add_service(reflection_service))
    })
    .await
}
