use serde::{Deserialize, Serialize};

/// 区域迁移命令
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrateRegionCommand {
    pub id: String,
    pub new_region_id: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrateRegionResponse {
    pub success: bool,
}
