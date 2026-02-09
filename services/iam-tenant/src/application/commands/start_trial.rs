use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 开始试用命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartTrialCommand {
    pub id: String,
    pub trial_days: u32,
}

/// 开始试用响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartTrialResponse {
    pub trial_end_date: DateTime<Utc>,
}
