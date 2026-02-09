use serde::{Deserialize, Serialize};

/// 切换功能开关命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleFeatureCommand {
    /// 租户 ID
    pub tenant_id: String,
    /// 功能键
    pub feature_key: String,
    /// 是否启用
    pub enabled: bool,
}

/// 切换功能开关命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleFeatureResponse {
    /// 是否成功
    pub success: bool,
}
