//! gRPC 服务实现

mod conversions;
mod tenant_service_impl;

pub use tenant_service_impl::TenantServiceImpl;

// 重新导出 proto 生成的类型
pub use cuba::iam::tenant::tenant_service_server::{TenantService, TenantServiceServer};

// 包含 tonic 生成的代码
pub mod cuba {
    pub mod iam {
        pub mod tenant {
            tonic::include_proto!("cuba.iam.tenant");
        }
    }
}
