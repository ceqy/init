#![allow(dead_code)]
//! 服务配置模块

use serde::{Deserialize, Serialize};

/// 租户服务配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantServiceConfig {
    /// 最大租户数量限制
    pub max_tenants: Option<usize>,
    
    /// 租户代码最小长度
    pub tenant_code_min_length: usize,
    
    /// 租户代码最大长度
    pub tenant_code_max_length: usize,
}

impl Default for TenantServiceConfig {
    fn default() -> Self {
        Self {
            max_tenants: None,
            tenant_code_min_length: 2,
            tenant_code_max_length: 20,
        }
    }
}
