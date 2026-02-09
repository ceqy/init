use serde::{Deserialize, Serialize};

/// 检查特性是否启用命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckFeatureEnabledCommand {
    pub tenant_id: String,
    pub feature_key: String,
}

/// 检查特性是否启用响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckFeatureEnabledResponse {
    pub enabled: bool,
    pub config: Option<String>,
}
