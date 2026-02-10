use serde::{Deserialize, Serialize};

use super::get_tenant::TenantDto;

/// 列表查询租户查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListTenantsQuery {
    /// 状态过滤
    pub status: Option<String>,
    /// 区域过滤
    pub region_id: Option<String>,
    /// 页码
    pub page: i32,
    /// 页大小
    pub page_size: i32,
}

/// 列表查询租户响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListTenantsResponse {
    /// 租户列表
    pub items: Vec<TenantDto>,
    /// 总数
    pub total_count: i64,
}
