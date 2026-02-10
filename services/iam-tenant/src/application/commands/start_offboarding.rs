use serde::{Deserialize, Serialize};

/// 开始下线流程命令
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartOffboardingCommand {
    pub id: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartOffboardingResponse {
    pub success: bool,
}
