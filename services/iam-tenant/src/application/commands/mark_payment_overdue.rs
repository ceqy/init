use serde::{Deserialize, Serialize};

/// 标记支付逾期命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkPaymentOverdueCommand {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkPaymentOverdueResponse {
    pub success: bool,
}
