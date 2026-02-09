//! gRPC 客户端

pub mod auth {
    tonic::include_proto!("iam.auth.v1");
}

pub mod user {
    tonic::include_proto!("iam.user.v1");
}

pub mod audit {
    tonic::include_proto!("iam.audit.v1");
}

pub mod tenant {
    tonic::include_proto!("cuba.iam.tenant");
}

use audit::audit_service_client::AuditServiceClient;
use auth::auth_service_client::AuthServiceClient;
use std::time::Duration;
use tenant::tenant_service_client::TenantServiceClient;
use tonic::transport::Channel;
use user::user_service_client::UserServiceClient;

/// gRPC 客户端集合
#[derive(Clone)]
pub struct GrpcClients {
    pub auth: AuthServiceClient<Channel>,
    pub user: UserServiceClient<Channel>,
    pub audit: AuditServiceClient<Channel>,
    pub tenant: TenantServiceClient<Channel>,
}

impl GrpcClients {
    /// 创建新的 gRPC 客户端集合
    ///
    /// 使用 connect_lazy 延迟连接，避免后端未启动时 Gateway 崩溃
    #[allow(dead_code)]
    pub fn new(iam_endpoint: String) -> Result<Self, Box<dyn std::error::Error>> {
        let channel = Channel::from_shared(iam_endpoint)?
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .keep_alive_timeout(Duration::from_secs(20))
            .keep_alive_while_idle(true)
            .http2_adaptive_window(true)
            .initial_connection_window_size(1024 * 1024)
            .initial_stream_window_size(1024 * 1024)
            .concurrency_limit(1000)
            .connect_lazy();

        Ok(Self {
            auth: AuthServiceClient::new(channel.clone()),
            user: UserServiceClient::new(channel.clone()),
            audit: AuditServiceClient::new(channel.clone()),
            tenant: TenantServiceClient::new(channel),
        })
    }

    /// 创建新的 gRPC 客户端集合（支持多个端点）
    ///
    /// 使用 connect_lazy 延迟连接，避免后端未启动时 Gateway 崩溃
    pub fn new_multi(
        iam_endpoint: String,
        tenant_endpoint: String,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // IAM 服务连接
        let iam_channel = Channel::from_shared(iam_endpoint)?
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .keep_alive_timeout(Duration::from_secs(20))
            .keep_alive_while_idle(true)
            .http2_adaptive_window(true)
            .initial_connection_window_size(1024 * 1024)
            .initial_stream_window_size(1024 * 1024)
            .concurrency_limit(1000)
            .connect_lazy();

        // Tenant 服务连接
        let tenant_channel = Channel::from_shared(tenant_endpoint)?
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .keep_alive_timeout(Duration::from_secs(20))
            .keep_alive_while_idle(true)
            .http2_adaptive_window(true)
            .initial_connection_window_size(1024 * 1024)
            .initial_stream_window_size(1024 * 1024)
            .concurrency_limit(1000)
            .connect_lazy();

        Ok(Self {
            auth: AuthServiceClient::new(iam_channel.clone()),
            user: UserServiceClient::new(iam_channel.clone()),
            audit: AuditServiceClient::new(iam_channel),
            tenant: TenantServiceClient::new(tenant_channel),
        })
    }
}
