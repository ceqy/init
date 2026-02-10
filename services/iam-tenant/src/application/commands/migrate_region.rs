use serde::{Deserialize, Serialize};

/// 区域迁移命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrateRegionCommand {
    pub id: String,
    pub new_region_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrateRegionResponse {
    pub success: bool,
}
