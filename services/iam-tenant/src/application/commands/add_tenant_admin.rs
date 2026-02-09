use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddTenantAdminCommand {
    pub tenant_id: String,
    pub user_id: String,
    pub role: String,
    pub invited_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddTenantAdminResponse {
    pub id: String,
}
