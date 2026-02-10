use serde::{Deserialize, Serialize};

/// 取消订阅命令
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelSubscriptionCommand {
    pub tenant_id: String,
    /// 是否立即取消（否则在当前周期结束时取消）
    pub immediate: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelSubscriptionResponse {
    pub success: bool,
}
