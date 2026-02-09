use serde::{Deserialize, Serialize};

use super::get_tenant_admin::TenantAdminDto;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListTenantAdminsQuery {
    pub tenant_id: String,
    pub page: i32,
    pub page_size: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListTenantAdminsResponse {
    pub items: Vec<TenantAdminDto>,
    pub total_count: i64,
}
