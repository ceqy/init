//! Integration tests for Vault adapter
//!
//! These tests require a running Vault server with the following setup:
//! - Vault running at http://10.0.0.10:10018
//! - AppRole authentication enabled
//! - Environment variables: VAULT_ROLE_ID, VAULT_SECRET_ID
//! - Secrets configured at secret/infra/* paths

use adapter_vault::{VaultClient, VaultConfigBuilder};

/// Test reading PostgreSQL credentials from Vault
/// This is a read-only test that doesn't require write permissions
#[tokio::test]
#[ignore] // Requires running Vault server
async fn test_read_postgresql_credentials() {
    let config = VaultConfigBuilder::new("http://10.0.0.10:10018")
        .with_approle(
            std::env::var("VAULT_ROLE_ID").expect("VAULT_ROLE_ID not set"),
            std::env::var("VAULT_SECRET_ID").expect("VAULT_SECRET_ID not set"),
        )
        .build();

    let client = VaultClient::new(config)
        .await
        .expect("Failed to create Vault client");

    // Read PostgreSQL credentials using new infra/ path
    let pg_creds = client
        .get_secret("infra/database/postgresql")
        .await
        .expect("Failed to read PostgreSQL credentials");

    assert!(pg_creds.contains_key("host"), "Should have host field");
    assert!(pg_creds.contains_key("port"), "Should have port field");
    assert!(
        pg_creds.contains_key("username"),
        "Should have username field"
    );
    assert!(
        pg_creds.contains_key("password"),
        "Should have password field"
    );

    // Verify values
    assert_eq!(pg_creds.get("host").unwrap(), "10.0.0.10");
    assert_eq!(pg_creds.get("port").unwrap(), "5432");
    assert_eq!(pg_creds.get("username").unwrap(), "postgres");

    println!("✅ PostgreSQL credentials read successfully");
}

/// Test reading Redis credentials from Vault
#[tokio::test]
#[ignore] // Requires running Vault server
async fn test_read_redis_credentials() {
    let config = VaultConfigBuilder::new("http://10.0.0.10:10018")
        .with_approle(
            std::env::var("VAULT_ROLE_ID").expect("VAULT_ROLE_ID not set"),
            std::env::var("VAULT_SECRET_ID").expect("VAULT_SECRET_ID not set"),
        )
        .build();

    let client = VaultClient::new(config)
        .await
        .expect("Failed to create Vault client");

    let redis_creds = client
        .get_secret("infra/database/redis")
        .await
        .expect("Failed to read Redis credentials");

    assert!(redis_creds.contains_key("host"), "Should have host field");
    assert!(redis_creds.contains_key("port"), "Should have port field");
    assert!(
        redis_creds.contains_key("password"),
        "Should have password field"
    );

    assert_eq!(redis_creds.get("host").unwrap(), "10.0.0.10");
    assert_eq!(redis_creds.get("port").unwrap(), "6379");

    println!("✅ Redis credentials read successfully");
}

/// Test reading MinIO credentials from Vault
#[tokio::test]
#[ignore] // Requires running Vault server
async fn test_read_minio_credentials() {
    let config = VaultConfigBuilder::new("http://10.0.0.10:10018")
        .with_approle(
            std::env::var("VAULT_ROLE_ID").expect("VAULT_ROLE_ID not set"),
            std::env::var("VAULT_SECRET_ID").expect("VAULT_SECRET_ID not set"),
        )
        .build();

    let client = VaultClient::new(config)
        .await
        .expect("Failed to create Vault client");

    let minio_creds = client
        .get_secret("infra/storage/minio")
        .await
        .expect("Failed to read MinIO credentials");

    assert!(minio_creds.contains_key("host"), "Should have host field");
    assert!(
        minio_creds.contains_key("access_key"),
        "Should have access_key field"
    );
    assert!(
        minio_creds.contains_key("secret_key"),
        "Should have secret_key field"
    );

    println!("✅ MinIO credentials read successfully");
}

/// Test reading a specific field from a secret
#[tokio::test]
#[ignore] // Requires running Vault server
async fn test_read_specific_field() {
    let config = VaultConfigBuilder::new("http://10.0.0.10:10018")
        .with_approle(
            std::env::var("VAULT_ROLE_ID").expect("VAULT_ROLE_ID not set"),
            std::env::var("VAULT_SECRET_ID").expect("VAULT_SECRET_ID not set"),
        )
        .build();

    let client = VaultClient::new(config)
        .await
        .expect("Failed to create Vault client");

    // Read specific field
    let host = client
        .get_secret_field("infra/database/postgresql", "host")
        .await
        .expect("Failed to read host field");

    assert_eq!(host, "10.0.0.10");

    // Try to read non-existent field
    let result = client
        .get_secret_field("infra/database/postgresql", "nonexistent_field")
        .await;

    assert!(result.is_err(), "Should return error for missing field");

    println!("✅ Field reading works correctly");
}

/// Test that non-existent secrets return appropriate errors
#[tokio::test]
#[ignore] // Requires running Vault server
async fn test_nonexistent_secret() {
    let config = VaultConfigBuilder::new("http://10.0.0.10:10018")
        .with_approle(
            std::env::var("VAULT_ROLE_ID").expect("VAULT_ROLE_ID not set"),
            std::env::var("VAULT_SECRET_ID").expect("VAULT_SECRET_ID not set"),
        )
        .build();

    let client = VaultClient::new(config)
        .await
        .expect("Failed to create Vault client");

    let result = client.get_secret("infra/nonexistent/path").await;
    assert!(
        result.is_err(),
        "Should return error for nonexistent secret"
    );

    println!("✅ Non-existent secret handling works correctly");
}
