use serde::{Deserialize, Serialize};

/// 更新配额命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateQuotaCommand {
    /// 租户 ID
    pub tenant_id: String,
    /// 资源类型
    pub resource_type: String,
    /// 增量
    pub amount: i64,
}

/// 更新配额命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateQuotaResponse {
    /// 是否成功
    pub success: bool,
    /// 新使用量
    pub new_usage: i64,
}
