use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTenantAdminRoleCommand {
    pub tenant_id: String,
    pub user_id: String,
    pub new_role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTenantAdminRoleResponse {
    pub success: bool,
}
