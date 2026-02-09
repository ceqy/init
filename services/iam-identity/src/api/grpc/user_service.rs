//! UserService gRPC 实现
//!
//! 提供用户管理相关的 gRPC 接口

use std::str::FromStr;
use std::sync::Arc;

use tonic::{Request, Response, Status};
use tracing::info;

use auth_core::{Claims, TokenService};
use common::{TenantId, UserId};
use cqrs_core::CommandHandler;

use crate::application::commands::user::{
    SendEmailVerificationCommand, SendPhoneVerificationCommand, VerifyEmailCommand,
    VerifyPhoneCommand,
};
use crate::application::handlers::user::{
    SendEmailVerificationHandler, SendPhoneVerificationHandler, VerifyEmailHandler,
    VerifyPhoneHandler,
};
use crate::domain::repositories::user::UserRepository;
use crate::domain::user::{User, UserStatus};
use crate::domain::value_objects::{Email, HashedPassword, Username};

use super::user_proto::{self, user_service_server::UserService, *};

use crate::infrastructure::events::{EventPublisher, IamDomainEvent};
use chrono::Utc;

use crate::domain::services::lock::LockService;
use crate::domain::services::storage::StorageService;

/// UserService 实现
pub struct UserServiceImpl {
    user_repo: Arc<dyn UserRepository>,
    token_service: Arc<TokenService>,
    event_publisher: Arc<dyn EventPublisher>,
    #[allow(dead_code)]
    storage_service: Option<Arc<dyn StorageService>>, // 可选注入
    send_email_verification_handler: Arc<SendEmailVerificationHandler>,
    verify_email_handler: Arc<VerifyEmailHandler>,
    send_phone_verification_handler: Arc<SendPhoneVerificationHandler>,
    verify_phone_handler: Arc<VerifyPhoneHandler>,
    lock_service: Option<Arc<dyn LockService>>,
    uow_factory: Arc<dyn crate::domain::unit_of_work::UnitOfWorkFactory>,
}

impl UserServiceImpl {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        token_service: Arc<TokenService>,
        event_publisher: Arc<dyn EventPublisher>,
        storage_service: Option<Arc<dyn StorageService>>,
        send_email_verification_handler: Arc<SendEmailVerificationHandler>,
        verify_email_handler: Arc<VerifyEmailHandler>,
        send_phone_verification_handler: Arc<SendPhoneVerificationHandler>,
        verify_phone_handler: Arc<VerifyPhoneHandler>,
        lock_service: Option<Arc<dyn LockService>>,
        uow_factory: Arc<dyn crate::domain::unit_of_work::UnitOfWorkFactory>,
    ) -> Self {
        Self {
            user_repo,
            token_service,
            event_publisher,
            storage_service,
            send_email_verification_handler,
            verify_email_handler,
            send_phone_verification_handler,
            verify_phone_handler,
            lock_service,
            uow_factory,
        }
    }

    /// 将领域实体转换为 Proto User
    fn user_to_proto(&self, user: &User) -> user_proto::User {
        user_proto::User {
            id: user.id.0.to_string(),
            username: user.username.as_str().to_string(),
            email: user.email.as_str().to_string(),
            display_name: user.display_name.clone().unwrap_or_default(),
            phone: user.phone.clone().unwrap_or_default(),
            avatar_url: user.avatar_url.clone().unwrap_or_default(),
            tenant_id: user.tenant_id.0.to_string(),
            role_ids: user.role_ids.clone(),
            status: format!("{:?}", user.status),
            language: user.language.clone(),
            timezone: user.timezone.clone(),
            two_factor_enabled: user.two_factor_enabled,
            last_login_at: user.last_login_at.map(|dt| prost_types::Timestamp {
                seconds: dt.timestamp(),
                nanos: dt.timestamp_subsec_nanos() as i32,
            }),
            audit_info: Some(user_proto::AuditInfo {
                created_at: Some(prost_types::Timestamp {
                    seconds: user.audit_info.created_at.timestamp(),
                    nanos: user.audit_info.created_at.timestamp_subsec_nanos() as i32,
                }),
                created_by: user
                    .audit_info
                    .created_by
                    .as_ref()
                    .map(|id| id.0.to_string())
                    .unwrap_or_default(),
                updated_at: Some(prost_types::Timestamp {
                    seconds: user.audit_info.updated_at.timestamp(),
                    nanos: user.audit_info.updated_at.timestamp_subsec_nanos() as i32,
                }),
                updated_by: user
                    .audit_info
                    .updated_by
                    .as_ref()
                    .map(|id| id.0.to_string())
                    .unwrap_or_default(),
            }),
        }
    }

    /// 从请求 metadata 中验证 token 并获取 claims
    #[allow(clippy::result_large_err)]
    fn validate_request_token<T>(&self, request: &Request<T>) -> Result<Claims, Status> {
        let token = request
            .metadata()
            .get("authorization")
            .and_then(|t| t.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .ok_or_else(|| Status::unauthenticated("Missing or invalid token"))?;

        self.token_service
            .validate_token(token)
            .map_err(|_| Status::unauthenticated("Invalid token"))
    }
}

#[tonic::async_trait]
impl UserService for UserServiceImpl {
    /// 注册新用户
    async fn register(
        &self,
        request: Request<RegisterRequest>,
    ) -> Result<Response<RegisterResponse>, Status> {
        let req = request.into_inner();
        info!("Registering new user: {}", req.username);

        // 解析租户 ID
        let tenant_id = TenantId::from_str(&req.tenant_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid tenant_id: {}", e)))?;

        // 创建值对象
        let username = Username::new(&req.username)
            .map_err(|e| Status::invalid_argument(format!("Invalid username: {}", e)))?;

        let email = Email::new(&req.email)
            .map_err(|e| Status::invalid_argument(format!("Invalid email: {}", e)))?;

        // 获取分布式锁 (如果已配置)
        let lock_key = format!("lock:user:{}:{}", tenant_id.0, username.as_str());
        let lock_token = if let Some(lock_service) = &self.lock_service {
            match lock_service.acquire(&lock_key, 30).await {
                Ok(Some(token)) => Some(token),
                Ok(None) => {
                    return Err(Status::aborted(
                        "User registration conflict, please try again",
                    ));
                }
                Err(e) => return Err(Status::internal(format!("Failed to acquire lock: {}", e))),
            }
        } else {
            None
        };

        // 使用闭包或简单的块来确保逻辑执行，最后释放锁
        // 由于 Rust async 闭包支持有限，这里直接写逻辑，在该方法最后手动释放

        let result = async {
            // 开始事务
            let uow = self
                .uow_factory
                .begin()
                .await
                .map_err(|e| Status::internal(e.to_string()))?;
            let user_repo = uow.users();

            // 检查用户名和邮箱是否已存在
            if user_repo
                .exists_by_username(&username, &tenant_id)
                .await
                .map_err(|e| Status::internal(e.to_string()))?
            {
                return Err(Status::already_exists("Username already exists"));
            }

            if user_repo
                .exists_by_email(&email, &tenant_id)
                .await
                .map_err(|e| Status::internal(e.to_string()))?
            {
                return Err(Status::already_exists("Email already exists"));
            }

            // 哈希密码
            let password_hash = HashedPassword::from_plain(&req.password)
                .map_err(|e| Status::internal(format!("Failed to hash password: {}", e)))?;

            // 创建用户
            let mut user = User::new(username, email, password_hash, tenant_id);

            if !req.display_name.is_empty() {
                user.display_name = Some(req.display_name);
            }

            if !req.phone.is_empty() {
                user.phone = Some(req.phone);
            }

            // 分配角色
            for role_id in req.role_ids {
                user.add_role(role_id);
            }

            // 保存用户
            user_repo
                .save(&user)
                .await
                .map_err(|e| Status::internal(e.to_string()))?;

            // 提交事务
            uow.commit()
                .await
                .map_err(|e| Status::internal(e.to_string()))?;

            // 发布用户创建事件
            self.event_publisher
                .publish(IamDomainEvent::UserCreated {
                    user_id: user.id.clone(),
                    tenant_id: user.tenant_id.clone(),
                    username: user.username.as_str().to_string(),
                    email: user.email.as_str().to_string(),
                    timestamp: Utc::now(),
                })
                .await;

            info!("User registered successfully: {}", user.id);

            Ok(Response::new(RegisterResponse {
                user_id: user.id.0.to_string(),
                user: Some(self.user_to_proto(&user)),
            }))
        }
        .await;

        // 释放锁
        if let Some(token) = lock_token {
            if let Some(lock_service) = &self.lock_service {
                if let Err(e) = lock_service.release(&token).await {
                    tracing::warn!("Failed to release lock {}: {}", lock_key, e);
                }
            }
        }

        result
    }

    /// 获取用户信息
    async fn get_user(
        &self,
        request: Request<GetUserRequest>,
    ) -> Result<Response<GetUserResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        Ok(Response::new(GetUserResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 获取当前用户（从 AuthService 迁移）
    async fn get_current_user(
        &self,
        request: Request<GetCurrentUserRequest>,
    ) -> Result<Response<GetCurrentUserResponse>, Status> {
        let req = request.into_inner();

        // 验证令牌并获取用户 ID
        let claims = self
            .token_service
            .validate_token(&req.access_token)
            .map_err(|e| Status::unauthenticated(format!("Invalid token: {}", e)))?;

        let user_id = UserId::from_str(&claims.sub)
            .map_err(|e| Status::internal(format!("Invalid user_id in token: {}", e)))?;

        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        Ok(Response::new(GetCurrentUserResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 更新用户信息
    async fn update_user(
        &self,
        request: Request<UpdateUserRequest>,
    ) -> Result<Response<UpdateUserResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let mut user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        // 更新字段
        if !req.username.is_empty() {
            user.username = Username::new(&req.username)
                .map_err(|e| Status::invalid_argument(format!("Invalid username: {}", e)))?;
        }

        if !req.email.is_empty() {
            user.email = Email::new(&req.email)
                .map_err(|e| Status::invalid_argument(format!("Invalid email: {}", e)))?;
        }

        if !req.display_name.is_empty() {
            user.display_name = Some(req.display_name.clone());
        }

        if !req.phone.is_empty() {
            user.phone = Some(req.phone.clone());
        }

        if !req.avatar_url.is_empty() {
            user.avatar_url = Some(req.avatar_url.clone());
        }

        if !req.language.is_empty() {
            user.language = req.language.clone();
        }

        if !req.timezone.is_empty() {
            user.timezone = req.timezone.clone();
        }

        if !req.status.is_empty() {
            user.status = match req.status.as_str() {
                "Active" => UserStatus::Active,
                "Inactive" => UserStatus::Inactive,
                "Locked" => UserStatus::Locked,
                "PendingVerification" => UserStatus::PendingVerification,
                _ => return Err(Status::invalid_argument("Invalid status")),
            };
        }

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        // 收集更新的字段作为审计记录
        let mut updated_fields = Vec::new();
        if !req.username.is_empty() {
            updated_fields.push("username".to_string());
        }
        if !req.email.is_empty() {
            updated_fields.push("email".to_string());
        }
        if !req.display_name.is_empty() {
            updated_fields.push("display_name".to_string());
        }
        if !req.phone.is_empty() {
            updated_fields.push("phone".to_string());
        }
        if !req.avatar_url.is_empty() {
            updated_fields.push("avatar_url".to_string());
        }
        if !req.language.is_empty() {
            updated_fields.push("language".to_string());
        }
        if !req.timezone.is_empty() {
            updated_fields.push("timezone".to_string());
        }
        if !req.status.is_empty() {
            updated_fields.push("status".to_string());
        }

        // 发布用户更新事件
        if !updated_fields.is_empty() {
            self.event_publisher
                .publish(IamDomainEvent::UserUpdated {
                    user_id: user.id.clone(),
                    tenant_id: user.tenant_id.clone(),
                    updated_fields,
                    timestamp: Utc::now(),
                })
                .await;
        }

        Ok(Response::new(UpdateUserResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 更新个人资料（从 AuthService 迁移）
    async fn update_profile(
        &self,
        request: Request<UpdateProfileRequest>,
    ) -> Result<Response<UpdateProfileResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        // 验证用户只能更新自己的资料
        let req = request.into_inner();
        if claims.sub != req.user_id {
            return Err(Status::permission_denied(
                "Cannot update other user's profile",
            ));
        }

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let mut user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        // 只更新个人资料相关字段
        if !req.display_name.is_empty() {
            user.display_name = Some(req.display_name.clone());
        }

        if !req.email.is_empty() {
            user.email = Email::new(&req.email)
                .map_err(|e| Status::invalid_argument(format!("Invalid email: {}", e)))?;
        }

        if !req.phone.is_empty() {
            user.phone = Some(req.phone.clone());
        }

        if !req.avatar_url.is_empty() {
            user.avatar_url = Some(req.avatar_url.clone());
        }

        if !req.language.is_empty() {
            user.language = req.language.clone();
        }

        if !req.timezone.is_empty() {
            user.timezone = req.timezone.clone();
        }

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        // 收集更新的字段
        let mut updated_fields = Vec::new();
        if !req.display_name.is_empty() {
            updated_fields.push("display_name".to_string());
        }
        if !req.email.is_empty() {
            updated_fields.push("email".to_string());
        }
        if !req.phone.is_empty() {
            updated_fields.push("phone".to_string());
        }
        if !req.avatar_url.is_empty() {
            updated_fields.push("avatar_url".to_string());
        }
        if !req.language.is_empty() {
            updated_fields.push("language".to_string());
        }
        if !req.timezone.is_empty() {
            updated_fields.push("timezone".to_string());
        }

        // 发布用户资料更新事件
        if !updated_fields.is_empty() {
            self.event_publisher
                .publish(IamDomainEvent::UserProfileUpdated {
                    user_id: user.id.clone(),
                    tenant_id: user.tenant_id.clone(),
                    updated_fields,
                    timestamp: Utc::now(),
                })
                .await;
        }

        Ok(Response::new(UpdateProfileResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 删除用户
    async fn delete_user(
        &self,
        request: Request<DeleteUserRequest>,
    ) -> Result<Response<()>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        self.user_repo
            .delete(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        info!("User deleted: {}", user_id);

        Ok(Response::new(()))
    }

    /// 用户列表查询
    async fn list_users(
        &self,
        request: Request<ListUsersRequest>,
    ) -> Result<Response<ListUsersResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        // 覆盖请求中的 tenant_id (或验证必须匹配)
        if !req.tenant_id.is_empty() && req.tenant_id != tenant_id.0.to_string() {
            // 简单实现：忽略请求中的 tenant_id，强制使用 token 中的
        }

        // 解析状态
        let status = if !req.status.is_empty() {
            Some(req.status.as_str())
        } else {
            None
        };

        // 解析搜索关键词
        let search = if !req.search.is_empty() {
            Some(req.search.as_str())
        } else {
            None
        };

        // 分页参数
        let page = if req.page > 0 { req.page } else { 1 };
        let page_size = if req.page_size > 0 && req.page_size <= 100 {
            req.page_size
        } else {
            20
        };

        // 查询用户列表
        let (users, total) = self
            .user_repo
            .list(&tenant_id, status, search, &req.role_ids, page, page_size)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        // 转换为 proto
        let proto_users: Vec<user_proto::User> =
            users.iter().map(|u| self.user_to_proto(u)).collect();

        // 计算总页数
        let total_pages = ((total as f64) / (page_size as f64)).ceil() as i32;

        Ok(Response::new(ListUsersResponse {
            users: proto_users,
            page,
            page_size,
            total,
            total_pages,
        }))
    }

    /// 激活用户
    async fn activate_user(
        &self,
        request: Request<ActivateUserRequest>,
    ) -> Result<Response<ActivateUserResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let mut user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        user.activate();

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(ActivateUserResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 停用用户
    async fn deactivate_user(
        &self,
        request: Request<DeactivateUserRequest>,
    ) -> Result<Response<DeactivateUserResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let mut user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        user.deactivate();

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        info!("User deactivated: {}, reason: {}", user_id, req.reason);

        Ok(Response::new(DeactivateUserResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 锁定用户
    async fn lock_user(
        &self,
        request: Request<LockUserRequest>,
    ) -> Result<Response<LockUserResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let mut user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        user.lock();

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        info!("User locked: {}, reason: {}", user_id, req.reason);

        Ok(Response::new(LockUserResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 解锁用户
    async fn unlock_user(
        &self,
        request: Request<UnlockUserRequest>,
    ) -> Result<Response<UnlockUserResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let mut user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        user.activate(); // 解锁后激活

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        info!("User unlocked: {}", user_id);

        Ok(Response::new(UnlockUserResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 分配角色
    async fn assign_roles(
        &self,
        request: Request<AssignRolesRequest>,
    ) -> Result<Response<AssignRolesResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let mut user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        for role_id in req.role_ids {
            user.add_role(role_id);
        }

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(AssignRolesResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 移除角色
    async fn remove_roles(
        &self,
        request: Request<RemoveRolesRequest>,
    ) -> Result<Response<RemoveRolesResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        let tenant_id = TenantId::from_str(&claims.tenant_id)
            .map_err(|_| Status::internal("Invalid tenant ID"))?;

        let req = request.into_inner();

        let user_id = UserId::from_str(&req.user_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid user_id: {}", e)))?;

        let mut user = self
            .user_repo
            .find_by_id(&user_id, &tenant_id)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found("User not found"))?;

        for role_id in &req.role_ids {
            user.remove_role(role_id);
        }

        self.user_repo
            .update(&user)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(RemoveRolesResponse {
            user: Some(self.user_to_proto(&user)),
        }))
    }

    /// 获取用户角色
    async fn get_user_roles(
        &self,
        _request: Request<GetUserRolesRequest>,
    ) -> Result<Response<GetUserRolesResponse>, Status> {
        // 角色管理由独立的 RBAC 服务负责
        // 当 RBAC 服务实现后，这里应该通过 gRPC 调用 RBAC 服务
        Err(Status::unimplemented(
            "GetUserRoles is managed by RBAC service",
        ))
    }

    /// 发送邮箱验证码
    async fn send_email_verification(
        &self,
        request: Request<SendEmailVerificationRequest>,
    ) -> Result<Response<SendEmailVerificationResponse>, Status> {
        // 从 metadata 中获取 tenant_id - 必须在 into_inner 之前
        let tenant_id = request
            .metadata()
            .get("tenant-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let req = request.into_inner();
        info!("Sending email verification for user: {}", req.user_id);

        if tenant_id.is_empty() {
            return Err(Status::invalid_argument(
                "tenant_id is required in metadata",
            ));
        }

        // 创建命令
        let command = SendEmailVerificationCommand {
            user_id: req.user_id,
            tenant_id,
        };

        // 执行命令
        let result = self
            .send_email_verification_handler
            .handle(command)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(SendEmailVerificationResponse {
            success: result.success,
            message: result.message,
            expires_in_seconds: result.expires_in_seconds as i32,
        }))
    }

    /// 验证邮箱
    async fn verify_email(
        &self,
        request: Request<VerifyEmailRequest>,
    ) -> Result<Response<VerifyEmailResponse>, Status> {
        // 从 metadata 中获取 tenant_id - 必须在 into_inner 之前
        let tenant_id = request
            .metadata()
            .get("tenant-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let req = request.into_inner();
        info!("Verifying email for user: {}", req.user_id);

        if tenant_id.is_empty() {
            return Err(Status::invalid_argument(
                "tenant_id is required in metadata",
            ));
        }

        // 创建命令
        let command = VerifyEmailCommand {
            user_id: req.user_id,
            code: req.code,
            tenant_id,
        };

        // 执行命令
        let result = self
            .verify_email_handler
            .handle(command)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(VerifyEmailResponse {
            success: result.success,
            message: result.message,
        }))
    }

    /// 发送手机验证码
    async fn send_phone_verification(
        &self,
        request: Request<SendPhoneVerificationRequest>,
    ) -> Result<Response<SendPhoneVerificationResponse>, Status> {
        // 从 metadata 中获取 tenant_id - 必须在 into_inner 之前
        let tenant_id = request
            .metadata()
            .get("tenant-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let req = request.into_inner();
        info!("Sending phone verification for user: {}", req.user_id);

        if tenant_id.is_empty() {
            return Err(Status::invalid_argument(
                "tenant_id is required in metadata",
            ));
        }

        // 创建命令
        let command = SendPhoneVerificationCommand {
            user_id: req.user_id,
            tenant_id,
        };

        // 执行命令
        let result = self
            .send_phone_verification_handler
            .handle(command)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(SendPhoneVerificationResponse {
            success: result.success,
            message: result.message,
            expires_in_seconds: result.expires_in_seconds as i32,
        }))
    }

    /// 验证手机
    async fn verify_phone(
        &self,
        request: Request<VerifyPhoneRequest>,
    ) -> Result<Response<VerifyPhoneResponse>, Status> {
        // 从 metadata 中获取 tenant_id - 必须在 into_inner 之前
        let tenant_id = request
            .metadata()
            .get("tenant-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let req = request.into_inner();
        info!("Verifying phone for user: {}", req.user_id);

        if tenant_id.is_empty() {
            return Err(Status::invalid_argument(
                "tenant_id is required in metadata",
            ));
        }

        // 创建命令
        let command = VerifyPhoneCommand {
            user_id: req.user_id,
            code: req.code,
            tenant_id,
        };

        // 执行命令
        let result = self
            .verify_phone_handler
            .handle(command)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(VerifyPhoneResponse {
            success: result.success,
            message: result.message,
        }))
    }
}
