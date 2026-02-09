use serde::{Deserialize, Serialize};

/// 更新配置命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfigCommand {
    /// 租户 ID
    pub tenant_id: String,
    /// 配置类型
    pub config_type: String,
    /// 配置值 (JSON)
    pub config_value: serde_json::Value,
}

/// 更新配置命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfigResponse {
    /// 是否成功
    pub success: bool,
}
