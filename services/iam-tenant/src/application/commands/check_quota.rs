use serde::{Deserialize, Serialize};

/// 检查配额命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckQuotaCommand {
    /// 租户 ID
    pub tenant_id: String,
    /// 资源类型
    pub resource_type: String,
    /// 请求使用量
    pub requested_amount: i64,
}

/// 检查配额命令响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckQuotaResponse {
    /// 是否允许
    pub allowed: bool,
    /// 当前使用量
    pub current_usage: i64,
    /// 配额限制
    pub quota_limit: i64,
    /// 剩余配额
    pub remaining: i64,
}
