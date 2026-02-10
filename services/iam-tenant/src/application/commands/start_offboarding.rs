use serde::{Deserialize, Serialize};

/// 开始下线流程命令
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartOffboardingCommand {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartOffboardingResponse {
    pub success: bool,
}
