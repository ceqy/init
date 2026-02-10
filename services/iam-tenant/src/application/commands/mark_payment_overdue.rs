use serde::{Deserialize, Serialize};

/// 标记支付逾期命令
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkPaymentOverdueCommand {
    pub id: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkPaymentOverdueResponse {
    pub success: bool,
}
