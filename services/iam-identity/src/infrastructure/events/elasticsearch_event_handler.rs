use async_trait::async_trait;
use std::sync::Arc;
use tracing::error;

use crate::domain::repositories::user::UserRepository;
use crate::infrastructure::events::{EventPublisher, IamDomainEvent};
use crate::infrastructure::persistence::user::ElasticsearchUserRepository;

/// Elasticsearch 事件处理器
/// 负责将用户变更同步到 Elasticsearch 索引
pub struct ElasticsearchEventHandler {
    es_repo: Arc<ElasticsearchUserRepository>,
    user_repo: Arc<dyn UserRepository>,
}

impl ElasticsearchEventHandler {
    pub fn new(
        es_repo: Arc<ElasticsearchUserRepository>,
        user_repo: Arc<dyn UserRepository>,
    ) -> Self {
        Self { es_repo, user_repo }
    }

    async fn handle_user_update(&self, user_id: &common::UserId, tenant_id: &common::TenantId) {
        // 从数据库查询最新用户信息
        match self.user_repo.find_by_id(user_id, tenant_id).await {
            Ok(Some(user)) => {
                // 更新索引
                if let Err(e) = self.es_repo.index_user(&user).await {
                    error!("Failed to index user {}: {}", user_id, e);
                }
            }
            Ok(None) => {
                // 如果用户不存在，可能是被删除了，尝试从索引中删除
                if let Err(e) = self.es_repo.delete_user(&user_id.to_string()).await {
                    error!("Failed to delete user {}: {}", user_id, e);
                }
            }
            Err(e) => {
                error!("Failed to fetch user {}: {}", user_id, e);
            }
        }
    }
}

#[async_trait]
impl EventPublisher for ElasticsearchEventHandler {
    async fn publish(&self, event: IamDomainEvent) {
        match event {
            IamDomainEvent::UserCreated {
                user_id, tenant_id, ..
            }
            | IamDomainEvent::UserUpdated {
                user_id, tenant_id, ..
            }
            | IamDomainEvent::UserProfileUpdated {
                user_id, tenant_id, ..
            }
            | IamDomainEvent::PasswordChanged {
                user_id, tenant_id, ..
            }
            | IamDomainEvent::TwoFactorEnabled {
                user_id, tenant_id, ..
            }
            | IamDomainEvent::TwoFactorDisabled {
                user_id, tenant_id, ..
            } => {
                self.handle_user_update(&user_id, &tenant_id).await;
            }
            // 登录相关的事件不触发索引更新
            // IamDomainEvent::UserLoggedIn { .. } |
            // IamDomainEvent::UserLoggedOut { .. } |
            // IamDomainEvent::SessionCreated { .. } |
            // IamDomainEvent::SessionRevoked { .. } |
            // IamDomainEvent::OAuthClientCreated { .. } => {}
            _ => {}
        }
    }

    async fn publish_all(&self, events: Vec<IamDomainEvent>) {
        for event in events {
            self.publish(event).await;
        }
    }
}
