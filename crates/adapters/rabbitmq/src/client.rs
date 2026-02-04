//! RabbitMQ 客户端

use crate::config::RabbitMQConfig;
use errors::{AppError, AppResult};
use lapin::{Channel, Connection, ConnectionProperties};
use tracing::info;

/// RabbitMQ 客户端
pub struct RabbitMQClient {
    connection: Connection,
    channel: Channel,
    config: RabbitMQConfig,
}

impl RabbitMQClient {
    /// 创建新的 RabbitMQ 客户端
    pub async fn new(config: RabbitMQConfig) -> AppResult<Self> {
        let connection = Connection::connect(&config.url, ConnectionProperties::default())
            .await
            .map_err(|e| AppError::internal(format!("Failed to connect to RabbitMQ: {}", e)))?;

        let channel = connection
            .create_channel()
            .await
            .map_err(|e| AppError::internal(format!("Failed to create channel: {}", e)))?;

        info!("RabbitMQ client connected");

        Ok(Self {
            connection,
            channel,
            config,
        })
    }

    /// 获取 Channel
    pub fn channel(&self) -> &Channel {
        &self.channel
    }

    /// 获取 Connection
    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// 获取配置
    pub fn config(&self) -> &RabbitMQConfig {
        &self.config
    }

    /// 创建新的 Channel
    pub async fn create_channel(&self) -> AppResult<Channel> {
        self.connection
            .create_channel()
            .await
            .map_err(|e| AppError::internal(format!("Failed to create channel: {}", e)))
    }
}
