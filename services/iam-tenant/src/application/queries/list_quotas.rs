use serde::{Deserialize, Serialize};

use super::get_quota::QuotaDto;

/// 列表查询配额查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListQuotasQuery {
    /// 租户 ID
    pub tenant_id: String,
}

/// 列表查询配额响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListQuotasResponse {
    /// 配额列表
    pub items: Vec<QuotaDto>,
}
