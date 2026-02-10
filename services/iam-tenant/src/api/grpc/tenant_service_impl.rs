//! TenantService gRPC 实现

use std::sync::Arc;

use auth_core::{Claims, TokenService};
use tonic::{Request, Response, Status};

// Proto 生成的类型 - 使用别名避免冲突
use super::cuba::iam::tenant::{
    tenant_service_server::TenantService,
    // 请求类型
    ActivateTenantRequest, AddTenantAdminRequest, ArchiveTenantRequest,
    BatchGetTenantStatusRequest, CancelSubscriptionRequest,
    CheckFeatureEnabledRequest, CheckQuotaRequest, CreateSubscriptionRequest,
    CreateTenantRequest, DeleteTenantRequest, DowngradeSubscriptionRequest, GetConfigRequest,
    GetFeatureFlagRequest, GetQuotaRequest, GetSubscriptionRequest, GetTenantAdminRequest,
    GetTenantRequest, GetTenantStatusRequest, ListQuotasRequest, ListTenantAdminsRequest,
    ListTenantsRequest, MarkPaymentOverdueRequest, MigrateRegionRequest,
    RemoveTenantAdminRequest, RenewSubscriptionRequest, ResetQuotaRequest,
    ResumeTenantRequest, StartOffboardingRequest, StartTrialRequest, SuspendTenantRequest,
    ToggleFeatureRequest, UpdateConfigRequest, UpdateQuotaRequest, UpdateTenantAdminRoleRequest,
    UpdateTenantRequest, UpgradeSubscriptionRequest,
    // 响应类型 - 使用 Proto 前缀
    ActivateTenantResponse as ProtoActivateTenantResponse,
    AddTenantAdminResponse as ProtoAddTenantAdminResponse,
    ArchiveTenantResponse as ProtoArchiveTenantResponse,
    BatchGetTenantStatusResponse as ProtoBatchGetTenantStatusResponse,
    CancelSubscriptionResponse as ProtoCancelSubscriptionResponse,
    CheckFeatureEnabledResponse as ProtoCheckFeatureEnabledResponse,
    CheckQuotaResponse as ProtoCheckQuotaResponse,
    CreateSubscriptionResponse as ProtoCreateSubscriptionResponse,
    CreateTenantResponse as ProtoCreateTenantResponse,
    DeleteTenantResponse as ProtoDeleteTenantResponse,
    DowngradeSubscriptionResponse as ProtoDowngradeSubscriptionResponse,
    GetConfigResponse as ProtoGetConfigResponse,
    GetFeatureFlagResponse as ProtoGetFeatureFlagResponse,
    GetQuotaResponse as ProtoGetQuotaResponse,
    GetSubscriptionResponse as ProtoGetSubscriptionResponse,
    GetTenantAdminResponse as ProtoGetTenantAdminResponse,
    GetTenantResponse as ProtoGetTenantResponse,
    GetTenantStatusResponse as ProtoGetTenantStatusResponse,
    ListQuotasResponse as ProtoListQuotasResponse,
    ListTenantAdminsResponse as ProtoListTenantAdminsResponse,
    ListTenantsResponse as ProtoListTenantsResponse,
    MarkPaymentOverdueResponse as ProtoMarkPaymentOverdueResponse,
    MigrateRegionResponse as ProtoMigrateRegionResponse,
    RenewSubscriptionResponse as ProtoRenewSubscriptionResponse,
    ResetQuotaResponse as ProtoResetQuotaResponse,
    ResumeTenantResponse as ProtoResumeTenantResponse,
    StartOffboardingResponse as ProtoStartOffboardingResponse,
    StartTrialResponse as ProtoStartTrialResponse,
    SuspendTenantResponse as ProtoSuspendTenantResponse,
    ToggleFeatureResponse as ProtoToggleFeatureResponse,
    UpdateConfigResponse as ProtoUpdateConfigResponse,
    UpdateQuotaResponse as ProtoUpdateQuotaResponse,
    UpdateTenantResponse as ProtoUpdateTenantResponse,
    UpgradeSubscriptionResponse as ProtoUpgradeSubscriptionResponse,
    RemoveTenantAdminResponse as ProtoRemoveTenantAdminResponse,
    UpdateTenantAdminRoleResponse as ProtoUpdateTenantAdminRoleResponse,
    // 实体类型
    FeatureFlag, Subscription, Tenant, TenantAdmin as ProtoTenantAdmin, TenantConfig, TenantQuota,
};

use crate::application::commands::*;
use crate::application::handlers::*;
use crate::application::queries::*;
use crate::domain::entities::TenantId;
use crate::domain::repositories::*;
use crate::infrastructure::cache::{
    CachedFeatureFlag, CachedQuota, CachedTenantStatus, TenantCache,
};
use crate::domain::unit_of_work::UnitOfWorkFactory;
use crate::domain::services::lock::LockService;
use crate::infrastructure::events::EventPublisher;
use crate::infrastructure::events::EventStoreRepository;
use crate::infrastructure::singleflight::Singleflight;

use super::conversions::{to_audit_info, to_timestamp, to_timestamp_opt};

/// 将 AppError 映射为语义正确的 gRPC Status
fn app_error_to_status(err: errors::AppError) -> Status {
    use errors::AppError;
    match &err {
        AppError::NotFound(_) => Status::not_found(err.to_string()),
        AppError::Validation(_) => Status::invalid_argument(err.to_string()),
        AppError::Conflict(_) => Status::already_exists(err.to_string()),
        AppError::Forbidden(_) => Status::permission_denied(err.to_string()),
        AppError::Unauthorized(_) | AppError::Unauthenticated(_) => {
            Status::unauthenticated(err.to_string())
        }
        AppError::FailedPrecondition(_) => Status::failed_precondition(err.to_string()),
        AppError::ResourceExhausted(_) => Status::resource_exhausted(err.to_string()),
        _ => Status::internal(err.to_string()),
    }
}

/// TenantService gRPC 服务实现
#[derive(Clone)]
pub struct TenantServiceImpl {
    // Repositories
    tenant_repo: Arc<dyn TenantRepository>,
    subscription_repo: Arc<dyn SubscriptionRepository>,
    quota_repo: Arc<dyn TenantQuotaRepository>,
    feature_flag_repo: Arc<dyn FeatureFlagRepository>,
    config_repo: Arc<dyn TenantConfigRepository>,
    admin_repo: Arc<dyn TenantAdminRepository>,
    // Infrastructure
    token_service: Arc<TokenService>,
    tenant_cache: Arc<dyn TenantCache>,
    event_publisher: Arc<dyn EventPublisher>,
    #[allow(dead_code)] // 已注入，Handler 尚未使用
    lock_service: Option<Arc<dyn LockService>>,
    #[allow(dead_code)] // 已注入，审计查询端点尚未实现
    event_store_repo: Arc<dyn EventStoreRepository>,
    // Unit of Work
    uow_factory: Arc<dyn UnitOfWorkFactory>,
    // Singleflight — 缓存击穿防护
    sf_tenant_status: Arc<Singleflight<CachedTenantStatus>>,
    sf_quota: Arc<Singleflight<CachedQuota>>,
    sf_feature_flag: Arc<Singleflight<CachedFeatureFlag>>,
}

impl TenantServiceImpl {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tenant_repo: Arc<dyn TenantRepository>,
        subscription_repo: Arc<dyn SubscriptionRepository>,
        quota_repo: Arc<dyn TenantQuotaRepository>,
        feature_flag_repo: Arc<dyn FeatureFlagRepository>,
        config_repo: Arc<dyn TenantConfigRepository>,
        admin_repo: Arc<dyn TenantAdminRepository>,
        token_service: Arc<TokenService>,
        tenant_cache: Arc<dyn TenantCache>,
        event_publisher: Arc<dyn EventPublisher>,
        lock_service: Option<Arc<dyn LockService>>,
        event_store_repo: Arc<dyn EventStoreRepository>,
        uow_factory: Arc<dyn UnitOfWorkFactory>,
    ) -> Self {
        Self {
            tenant_repo,
            subscription_repo,
            quota_repo,
            feature_flag_repo,
            config_repo,
            admin_repo,
            token_service,
            tenant_cache,
            event_publisher,
            lock_service,
            event_store_repo,
            uow_factory,
            sf_tenant_status: Arc::new(Singleflight::new()),
            sf_quota: Arc::new(Singleflight::new()),
            sf_feature_flag: Arc::new(Singleflight::new()),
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

    /// 检查 claims 中是否包含所需权限
    #[allow(clippy::result_large_err)]
    fn require_permission(claims: &Claims, permission: &str) -> Result<(), Status> {
        if !claims.permissions.iter().any(|p| p == permission) {
            return Err(Status::permission_denied(format!(
                "Missing required permission: {}",
                permission
            )));
        }
        Ok(())
    }

    /// 验证租户处于可操作状态（非 DELETED / ARCHIVED）
    async fn require_tenant_operable(&self, tenant_id: &str) -> Result<(), Status> {
        let query = GetTenantQuery { id: tenant_id.to_string() };
        let handler = GetTenantHandler::new(self.tenant_repo.clone());
        let dto = handler.handle(query).await.map_err(|e| {
            Status::not_found(format!("Tenant not found: {}", e))
        })?;

        match dto.status.as_str() {
            "DELETED" => Err(Status::failed_precondition("Tenant has been deleted")),
            "ARCHIVED" => Err(Status::failed_precondition("Tenant has been archived")),
            "OFFBOARDING" => Err(Status::failed_precondition("Tenant is being offboarded")),
            _ => Ok(()),
        }
    }
}

#[tonic::async_trait]
impl TenantService for TenantServiceImpl {
    // ========== 租户 CRUD ==========

    async fn create_tenant(
        &self,
        request: Request<CreateTenantRequest>,
    ) -> Result<Response<ProtoCreateTenantResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:create")?;

        let req = request.into_inner();
        
        // 解析 region_id
        let region_id = uuid::Uuid::parse_str(&req.region_id)
            .map_err(|e| Status::invalid_argument(format!("Invalid region_id: {}", e)))?;
        
        let command = CreateTenantCommand {
            slug: req.slug,
            name: req.name,
            description: None,
            email: Some(req.email),
            phone: None,
            region_id,
            parent_tenant_id: if req.parent_tenant_id.is_empty() {
                None
            } else {
                Some(req.parent_tenant_id)
            },
            isolation_level: if req.isolation_level.is_empty() {
                None
            } else {
                Some(req.isolation_level)
            },
        };

        let handler = CreateTenantHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        let result = handler.handle(command).await.map_err(app_error_to_status)?;

        Ok(Response::new(ProtoCreateTenantResponse { id: result.id }))
    }

    async fn get_tenant(
        &self,
        request: Request<GetTenantRequest>,
    ) -> Result<Response<ProtoGetTenantResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        
        let query = GetTenantQuery { id: req.id };

        let handler = GetTenantHandler::new(self.tenant_repo.clone());
        let dto = handler.handle(query).await.map_err(app_error_to_status)?;

        // 转换为 proto Tenant
        let tenant = Tenant {
            id: dto.id,
            slug: dto.slug,
            domain: dto.domain.unwrap_or_default(),
            name: dto.name,
            description: dto.description.unwrap_or_default(),
            email: dto.contact_email.unwrap_or_default(),
            phone: dto.contact_phone.unwrap_or_default(),
            parent_tenant_id: dto.parent_tenant_id.unwrap_or_default(),
            hierarchy_level: dto.hierarchy_level as i32,
            region_id: dto.region_id,
            isolation_level: dto.isolation_level,
            status: dto.status,
            trial_start_date: to_timestamp_opt(dto.trial_start_date),
            trial_end_date: to_timestamp_opt(dto.trial_end_date),
            audit_info: Some(to_audit_info(
                dto.created_at,
                dto.created_by,
                dto.updated_at,
                dto.updated_by,
            )),
        };

        Ok(Response::new(ProtoGetTenantResponse {
            tenant: Some(tenant),
        }))
    }

    async fn update_tenant(
        &self,
        request: Request<UpdateTenantRequest>,
    ) -> Result<Response<ProtoUpdateTenantResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:update")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.id).await?;

        let command = UpdateTenantCommand {
            id: req.id,
            name: Some(req.name),
            description: Some(req.description),
            phone: Some(req.phone),
        };

        let handler = UpdateTenantHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(app_error_to_status)?;

        Ok(Response::new(ProtoUpdateTenantResponse { success: true }))
    }

    async fn delete_tenant(
        &self,
        request: Request<DeleteTenantRequest>,
    ) -> Result<Response<ProtoDeleteTenantResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:delete")?;

        let req = request.into_inner();
        
        let command = DeleteTenantCommand { id: req.id };

        let handler = DeleteTenantHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(app_error_to_status)?;

        Ok(Response::new(ProtoDeleteTenantResponse { success: true }))
    }

    async fn list_tenants(
        &self,
        request: Request<ListTenantsRequest>,
    ) -> Result<Response<ProtoListTenantsResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        
        let query = ListTenantsQuery {
            status: if req.status.is_empty() {
                None
            } else {
                Some(req.status)
            },
            region_id: if req.region_id.is_empty() {
                None
            } else {
                Some(req.region_id)
            },
            page: req.page,
            page_size: req.page_size,
        };

        let handler = ListTenantsHandler::new(self.tenant_repo.clone());
        let result = handler.handle(query).await.map_err(app_error_to_status)?;

        // 转换为 proto Tenant 列表
        let items = result
            .items
            .into_iter()
            .map(|dto| Tenant {
                id: dto.id,
                slug: dto.slug,
                domain: dto.domain.unwrap_or_default(),
                name: dto.name,
                description: dto.description.unwrap_or_default(),
                email: dto.contact_email.unwrap_or_default(),
                phone: dto.contact_phone.unwrap_or_default(),
                parent_tenant_id: dto.parent_tenant_id.unwrap_or_default(),
                hierarchy_level: dto.hierarchy_level as i32,
                region_id: dto.region_id,
                isolation_level: dto.isolation_level,
                status: dto.status,
                trial_start_date: to_timestamp_opt(dto.trial_start_date),
                trial_end_date: to_timestamp_opt(dto.trial_end_date),
                audit_info: Some(to_audit_info(
                    dto.created_at,
                    dto.created_by,
                    dto.updated_at,
                    dto.updated_by,
                )),
            })
            .collect();

        Ok(Response::new(ProtoListTenantsResponse {
            items,
            total_count: result.total_count,
        }))
    }

    // ========== 租户生命周期 ==========

    async fn activate_tenant(
        &self,
        request: Request<ActivateTenantRequest>,
    ) -> Result<Response<ProtoActivateTenantResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:activate")?;

        let req = request.into_inner();
        
        let command = ActivateTenantCommand { id: req.id };

        let handler = ActivateTenantHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to activate tenant: {}", e))
        })?;

        Ok(Response::new(ProtoActivateTenantResponse { success: true }))
    }

    async fn suspend_tenant(
        &self,
        request: Request<SuspendTenantRequest>,
    ) -> Result<Response<ProtoSuspendTenantResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:suspend")?;

        let req = request.into_inner();
        
        let command = SuspendTenantCommand {
            id: req.id,
            reason: Some(req.reason),
        };

        let handler = SuspendTenantHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to suspend tenant: {}", e))
        })?;

        Ok(Response::new(ProtoSuspendTenantResponse { success: true }))
    }

    async fn start_trial(
        &self,
        request: Request<StartTrialRequest>,
    ) -> Result<Response<ProtoStartTrialResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:activate")?;

        let req = request.into_inner();
        
        let command = StartTrialCommand {
            id: req.id,
            trial_days: req.trial_days as u32,
        };

        let handler = StartTrialHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        let result = handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to start trial: {}", e))
        })?;

        Ok(Response::new(ProtoStartTrialResponse {
            success: true,
            trial_end_date: Some(to_timestamp(result.trial_end_date)),
        }))
    }

    async fn resume_tenant(
        &self,
        request: Request<ResumeTenantRequest>,
    ) -> Result<Response<ProtoResumeTenantResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:resume")?;

        let req = request.into_inner();

        let command = ResumeTenantCommand { id: req.id };

        let handler = ResumeTenantHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to resume tenant: {}", e))
        })?;

        Ok(Response::new(ProtoResumeTenantResponse { success: true }))
    }

    async fn start_offboarding(
        &self,
        request: Request<StartOffboardingRequest>,
    ) -> Result<Response<ProtoStartOffboardingResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:offboard")?;

        let req = request.into_inner();

        let command = StartOffboardingCommand { id: req.id };

        let handler = StartOffboardingHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to start offboarding: {}", e))
        })?;

        Ok(Response::new(ProtoStartOffboardingResponse { success: true }))
    }

    async fn archive_tenant(
        &self,
        request: Request<ArchiveTenantRequest>,
    ) -> Result<Response<ProtoArchiveTenantResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:archive")?;

        let req = request.into_inner();

        let command = ArchiveTenantCommand { id: req.id };

        let handler = ArchiveTenantHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to archive tenant: {}", e))
        })?;

        Ok(Response::new(ProtoArchiveTenantResponse { success: true }))
    }

    async fn mark_payment_overdue(
        &self,
        request: Request<MarkPaymentOverdueRequest>,
    ) -> Result<Response<ProtoMarkPaymentOverdueResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:update")?;

        let req = request.into_inner();

        let command = MarkPaymentOverdueCommand { id: req.id };

        let handler = MarkPaymentOverdueHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to mark payment overdue: {}", e))
        })?;

        Ok(Response::new(ProtoMarkPaymentOverdueResponse { success: true }))
    }

    async fn migrate_region(
        &self,
        request: Request<MigrateRegionRequest>,
    ) -> Result<Response<ProtoMigrateRegionResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant:migrate")?;

        let req = request.into_inner();

        let command = MigrateRegionCommand {
            id: req.id,
            new_region_id: req.new_region_id,
        };

        let handler = MigrateRegionHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to migrate region: {}", e))
        })?;

        Ok(Response::new(ProtoMigrateRegionResponse { success: true }))
    }

    // ========== 订阅管理 ==========

    async fn create_subscription(
        &self,
        request: Request<CreateSubscriptionRequest>,
    ) -> Result<Response<ProtoCreateSubscriptionResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "subscription:create")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = CreateSubscriptionCommand {
            tenant_id: req.tenant_id,
            plan_type: req.plan_id,
            billing_cycle: Some(req.billing_cycle),
        };

        let handler = CreateSubscriptionHandler::new(
            self.uow_factory.clone(),
        );
        let result = handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to create subscription: {}", e))
        })?;

        Ok(Response::new(ProtoCreateSubscriptionResponse { id: result.id }))
    }

    async fn get_subscription(
        &self,
        request: Request<GetSubscriptionRequest>,
    ) -> Result<Response<ProtoGetSubscriptionResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        
        let query = GetSubscriptionQuery {
            tenant_id: req.tenant_id,
        };

        let handler = GetSubscriptionHandler::new(self.subscription_repo.clone());
        let dto = handler.handle(query).await.map_err(|e| {
            Status::not_found(format!("Subscription not found: {}", e))
        })?;

        let subscription = Subscription {
            id: dto.id,
            tenant_id: dto.tenant_id,
            plan_id: dto.plan_id,
            billing_cycle: dto.billing_cycle,
            current_period_start: Some(to_timestamp(dto.current_period_start)),
            current_period_end: Some(to_timestamp(dto.current_period_end)),
            stripe_customer_id: dto.stripe_customer_id.unwrap_or_default(),
            status: dto.status,
            audit_info: Some(to_audit_info(dto.created_at, None, dto.updated_at, None)),
        };

        Ok(Response::new(ProtoGetSubscriptionResponse {
            subscription: Some(subscription),
        }))
    }

    async fn upgrade_subscription(
        &self,
        request: Request<UpgradeSubscriptionRequest>,
    ) -> Result<Response<ProtoUpgradeSubscriptionResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "subscription:update")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = UpgradeSubscriptionCommand {
            tenant_id: req.tenant_id,
            new_plan_type: req.new_plan_id,
        };

        let handler = UpgradeSubscriptionHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to upgrade subscription: {}", e))
        })?;

        Ok(Response::new(ProtoUpgradeSubscriptionResponse { success: true }))
    }

    async fn downgrade_subscription(
        &self,
        request: Request<DowngradeSubscriptionRequest>,
    ) -> Result<Response<ProtoDowngradeSubscriptionResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "subscription:update")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = DowngradeSubscriptionCommand {
            tenant_id: req.tenant_id,
            new_plan_id: req.new_plan_id,
        };

        let handler = DowngradeSubscriptionHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to downgrade subscription: {}", e))
        })?;

        Ok(Response::new(ProtoDowngradeSubscriptionResponse { success: true }))
    }

    async fn cancel_subscription(
        &self,
        request: Request<CancelSubscriptionRequest>,
    ) -> Result<Response<ProtoCancelSubscriptionResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "subscription:cancel")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = CancelSubscriptionCommand {
            tenant_id: req.tenant_id,
            immediate: req.immediate,
        };

        let handler = CancelSubscriptionHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to cancel subscription: {}", e))
        })?;

        Ok(Response::new(ProtoCancelSubscriptionResponse { success: true }))
    }

    async fn renew_subscription(
        &self,
        request: Request<RenewSubscriptionRequest>,
    ) -> Result<Response<ProtoRenewSubscriptionResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "subscription:renew")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = RenewSubscriptionCommand {
            tenant_id: req.tenant_id,
        };

        let handler = RenewSubscriptionHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        let result = handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to renew subscription: {}", e))
        })?;

        let new_period_end = chrono::DateTime::parse_from_rfc3339(&result.new_period_end)
            .map(|dt| to_timestamp(dt.with_timezone(&chrono::Utc)))
            .ok();

        Ok(Response::new(ProtoRenewSubscriptionResponse {
            success: true,
            new_period_end,
        }))
    }

    // ========== 配额管理 ==========

    async fn check_quota(
        &self,
        request: Request<CheckQuotaRequest>,
    ) -> Result<Response<ProtoCheckQuotaResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        let tenant_id = &req.tenant_id;
        let quota_key = &req.quota_key;

        // 1. 先尝试从缓存获取配额信息
        if let Ok(Some(cached)) = self.tenant_cache.get_quota(tenant_id, quota_key).await {
            tracing::debug!(tenant_id = %tenant_id, quota_key = %quota_key, "Quota cache hit");
            let remaining = cached.limit_value - cached.current_usage;
            let allowed = req.amount <= remaining;
            return Ok(Response::new(ProtoCheckQuotaResponse {
                allowed,
                limit: cached.limit_value,
                current_usage: cached.current_usage,
                available: remaining,
            }));
        }

        // 2. 缓存未命中，通过 singleflight 从数据库查询（防止缓存击穿）
        tracing::debug!(tenant_id = %tenant_id, quota_key = %quota_key, "Quota cache miss");
        let sf_key = format!("{}:{}", tenant_id, quota_key);
        let quota_repo = self.quota_repo.clone();
        let tenant_cache = self.tenant_cache.clone();
        let tid = tenant_id.clone();
        let qk = quota_key.clone();
        let requested_amount = req.amount;

        let cached_quota = self
            .sf_quota
            .load(&sf_key, || async move {
                let command = CheckQuotaCommand {
                    tenant_id: tid.clone(),
                    resource_type: qk.clone(),
                    requested_amount,
                };
                let handler = CheckQuotaHandler::new(quota_repo);
                let result = handler
                    .handle(command)
                    .await
                    .map_err(|e| format!("Failed to check quota: {}", e))?;

                let cached = CachedQuota {
                    limit_value: result.quota_limit,
                    current_usage: result.current_usage,
                };
                // 写入缓存
                if let Err(e) = tenant_cache.cache_quota(&tid, &qk, &cached).await {
                    tracing::warn!(tenant_id = %tid, quota_key = %qk, error = %e, "Failed to cache quota");
                }
                Ok(cached)
            })
            .await
            .map_err(Status::internal)?;

        let remaining = cached_quota.limit_value - cached_quota.current_usage;
        let allowed = req.amount <= remaining;

        Ok(Response::new(ProtoCheckQuotaResponse {
            allowed,
            limit: cached_quota.limit_value,
            current_usage: cached_quota.current_usage,
            available: remaining,
        }))
    }

    async fn update_quota(
        &self,
        request: Request<UpdateQuotaRequest>,
    ) -> Result<Response<ProtoUpdateQuotaResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "quota:update")?;

        let req = request.into_inner();
        let tenant_id = req.tenant_id.clone();
        let quota_key = req.quota_key.clone();
        self.require_tenant_operable(&tenant_id).await?;

        let command = UpdateQuotaCommand {
            tenant_id: req.tenant_id,
            resource_type: req.quota_key,
            amount: req.amount,
        };

        let handler = UpdateQuotaHandler::new(self.uow_factory.clone());
        let result = handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to update quota: {}", e))
        })?;

        // 使缓存失效
        if let Err(e) = self.tenant_cache.invalidate_quota(&tenant_id, &quota_key).await {
            tracing::warn!(tenant_id = %tenant_id, quota_key = %quota_key, error = %e, "Failed to invalidate quota cache");
        }

        Ok(Response::new(ProtoUpdateQuotaResponse {
            success: true,
            new_usage: result.new_usage,
        }))
    }

    async fn get_quota(
        &self,
        request: Request<GetQuotaRequest>,
    ) -> Result<Response<ProtoGetQuotaResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        
        let query = GetQuotaQuery {
            tenant_id: req.tenant_id,
            resource_type: req.quota_key,
        };

        let handler = GetQuotaHandler::new(self.quota_repo.clone());
        let dto = handler.handle(query).await.map_err(|e| {
            Status::not_found(format!("Quota not found: {}", e))
        })?;

        let quota = TenantQuota {
            id: dto.id,
            tenant_id: dto.tenant_id,
            quota_key: dto.quota_key,
            limit_value: dto.limit_value,
            current_usage: dto.current_usage,
            reset_period: dto.reset_period.unwrap_or_default(),
            last_reset_at: to_timestamp_opt(dto.last_reset_at),
            audit_info: Some(to_audit_info(dto.created_at, None, dto.updated_at, None)),
        };

        Ok(Response::new(ProtoGetQuotaResponse {
            quota: Some(quota),
        }))
    }

    async fn list_quotas(
        &self,
        request: Request<ListQuotasRequest>,
    ) -> Result<Response<ProtoListQuotasResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        
        let query = ListQuotasQuery {
            tenant_id: req.tenant_id,
        };

        let handler = ListQuotasHandler::new(self.quota_repo.clone());
        let result = handler.handle(query).await.map_err(|e| {
            Status::internal(format!("Failed to list quotas: {}", e))
        })?;

        let items = result
            .items
            .into_iter()
            .map(|dto| TenantQuota {
                id: dto.id,
                tenant_id: dto.tenant_id,
                quota_key: dto.quota_key,
                limit_value: dto.limit_value,
                current_usage: dto.current_usage,
                reset_period: dto.reset_period.unwrap_or_default(),
                last_reset_at: to_timestamp_opt(dto.last_reset_at),
                audit_info: Some(to_audit_info(dto.created_at, None, dto.updated_at, None)),
            })
            .collect();

        Ok(Response::new(ProtoListQuotasResponse { items }))
    }

    async fn reset_quota(
        &self,
        request: Request<ResetQuotaRequest>,
    ) -> Result<Response<ProtoResetQuotaResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "quota:reset")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = ResetQuotaCommand {
            tenant_id: req.tenant_id,
            resource_type: req.resource_type,
        };

        let handler = ResetQuotaHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to reset quota: {}", e))
        })?;

        Ok(Response::new(ProtoResetQuotaResponse { success: true }))
    }

    // ========== 特性开关 ==========

    async fn check_feature_enabled(
        &self,
        request: Request<CheckFeatureEnabledRequest>,
    ) -> Result<Response<ProtoCheckFeatureEnabledResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        let tenant_id = &req.tenant_id;
        let feature_key = &req.feature_key;

        // 1. 先尝试从缓存获取
        if let Ok(Some(cached)) = self.tenant_cache.get_feature_flag(tenant_id, feature_key).await {
            tracing::debug!(tenant_id = %tenant_id, feature_key = %feature_key, "Feature flag cache hit");
            return Ok(Response::new(ProtoCheckFeatureEnabledResponse {
                enabled: cached.enabled,
                config: cached.config.unwrap_or_default(),
            }));
        }

        // 2. 缓存未命中，通过 singleflight 从数据库查询（防止缓存击穿）
        tracing::debug!(tenant_id = %tenant_id, feature_key = %feature_key, "Feature flag cache miss");
        let sf_key = format!("{}:{}", tenant_id, feature_key);
        let feature_flag_repo = self.feature_flag_repo.clone();
        let tenant_cache = self.tenant_cache.clone();
        let tid = tenant_id.clone();
        let fk = feature_key.clone();

        let cached_flag = self
            .sf_feature_flag
            .load(&sf_key, || async move {
                let command = CheckFeatureEnabledCommand {
                    tenant_id: tid.clone(),
                    feature_key: fk.clone(),
                };
                let handler = CheckFeatureEnabledHandler::new(feature_flag_repo);
                let result = handler
                    .handle(command)
                    .await
                    .map_err(|e| format!("Failed to check feature: {}", e))?;

                let cached = CachedFeatureFlag {
                    enabled: result.enabled,
                    config: result.config.clone(),
                };
                // 写入缓存
                if let Err(e) = tenant_cache.cache_feature_flag(&tid, &fk, &cached).await {
                    tracing::warn!(tenant_id = %tid, feature_key = %fk, error = %e, "Failed to cache feature flag");
                }
                Ok(cached)
            })
            .await
            .map_err(Status::internal)?;

        Ok(Response::new(ProtoCheckFeatureEnabledResponse {
            enabled: cached_flag.enabled,
            config: cached_flag.config.unwrap_or_default(),
        }))
    }

    async fn get_feature_flag(
        &self,
        request: Request<GetFeatureFlagRequest>,
    ) -> Result<Response<ProtoGetFeatureFlagResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        
        let query = GetFeatureFlagQuery {
            tenant_id: req.tenant_id,
            feature_key: req.feature_key,
        };

        let handler = GetFeatureFlagHandler::new(self.feature_flag_repo.clone());
        let dto = handler.handle(query).await.map_err(|e| {
            Status::not_found(format!("Feature flag not found: {}", e))
        })?;

        let feature_flag = FeatureFlag {
            id: dto.id,
            tenant_id: dto.tenant_id,
            feature_key: dto.feature_key,
            enabled: dto.enabled,
            config: dto.config.unwrap_or_default(),
            audit_info: Some(to_audit_info(dto.created_at, None, dto.updated_at, None)),
        };

        Ok(Response::new(ProtoGetFeatureFlagResponse {
            feature_flag: Some(feature_flag),
        }))
    }

    async fn toggle_feature(
        &self,
        request: Request<ToggleFeatureRequest>,
    ) -> Result<Response<ProtoToggleFeatureResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "feature:toggle")?;

        let req = request.into_inner();
        let tenant_id = req.tenant_id.clone();
        let feature_key = req.feature_key.clone();
        self.require_tenant_operable(&tenant_id).await?;

        let command = ToggleFeatureCommand {
            tenant_id: req.tenant_id,
            feature_key: req.feature_key,
            enabled: req.enabled,
        };

        let handler = ToggleFeatureHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to toggle feature: {}", e))
        })?;

        // 使缓存失效
        if let Err(e) = self.tenant_cache.invalidate_feature_flag(&tenant_id, &feature_key).await {
            tracing::warn!(tenant_id = %tenant_id, feature_key = %feature_key, error = %e, "Failed to invalidate feature flag cache");
        }

        Ok(Response::new(ProtoToggleFeatureResponse { success: true }))
    }

    // ========== 租户配置 ==========

    async fn get_config(
        &self,
        request: Request<GetConfigRequest>,
    ) -> Result<Response<ProtoGetConfigResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        
        let query = GetConfigQuery {
            tenant_id: req.tenant_id,
            config_type: req.config_type,
        };

        let handler = GetConfigHandler::new(self.config_repo.clone());
        let dto = handler.handle(query).await.map_err(|e| {
            Status::not_found(format!("Config not found: {}", e))
        })?;

        let config = TenantConfig {
            id: dto.id,
            tenant_id: dto.tenant_id,
            config_type: dto.config_type,
            config_data: dto.config_data,
            audit_info: Some(to_audit_info(dto.created_at, None, dto.updated_at, None)),
        };

        Ok(Response::new(ProtoGetConfigResponse {
            config: Some(config),
        }))
    }

    async fn update_config(
        &self,
        request: Request<UpdateConfigRequest>,
    ) -> Result<Response<ProtoUpdateConfigResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "config:update")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = UpdateConfigCommand {
            tenant_id: req.tenant_id,
            config_type: req.config_type,
            config_value: serde_json::from_str(&req.config_data).map_err(|e| {
                Status::invalid_argument(format!("Invalid config data: {}", e))
            })?,
        };

        let handler = UpdateConfigHandler::new(self.uow_factory.clone(), self.event_publisher.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to update config: {}", e))
        })?;

        Ok(Response::new(ProtoUpdateConfigResponse { success: true }))
    }

    // ========== 跨服务集成 ==========

    async fn get_tenant_status(
        &self,
        request: Request<GetTenantStatusRequest>,
    ) -> Result<Response<ProtoGetTenantStatusResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();
        let tenant_id = &req.tenant_id;

        // 1. 先尝试从缓存获取
        if let Ok(Some(cached)) = self.tenant_cache.get_tenant_status(tenant_id).await {
            tracing::debug!(tenant_id = %tenant_id, "Tenant status cache hit");
            return Ok(Response::new(ProtoGetTenantStatusResponse {
                status: cached.status,
                region_id: cached.region_id,
                isolation_level: cached.isolation_level,
                can_access: cached.can_access,
            }));
        }

        // 2. 缓存未命中，通过 singleflight 从数据库查询（防止缓存击穿）
        tracing::debug!(tenant_id = %tenant_id, "Tenant status cache miss");
        let sf_key = tenant_id.clone();
        let tenant_repo = self.tenant_repo.clone();
        let tenant_cache = self.tenant_cache.clone();
        let tid = tenant_id.clone();

        let cached_status = self
            .sf_tenant_status
            .load(&sf_key, || async move {
                let query = GetTenantQuery { id: tid.clone() };
                let handler = GetTenantHandler::new(tenant_repo);
                let dto = handler
                    .handle(query)
                    .await
                    .map_err(|e| format!("Tenant not found: {}", e))?;

                let can_access =
                    matches!(dto.status.as_str(), "ACTIVE" | "TRIAL" | "PAYMENT_OVERDUE");

                let cached = CachedTenantStatus {
                    status: dto.status,
                    region_id: dto.region_id,
                    isolation_level: dto.isolation_level,
                    can_access,
                };
                // 写入缓存
                if let Err(e) = tenant_cache.cache_tenant_status(&tid, &cached).await {
                    tracing::warn!(tenant_id = %tid, error = %e, "Failed to cache tenant status");
                }
                Ok(cached)
            })
            .await
            .map_err(Status::not_found)?;

        Ok(Response::new(ProtoGetTenantStatusResponse {
            status: cached_status.status,
            region_id: cached_status.region_id,
            isolation_level: cached_status.isolation_level,
            can_access: cached_status.can_access,
        }))
    }

    async fn batch_get_tenant_status(
        &self,
        request: Request<BatchGetTenantStatusRequest>,
    ) -> Result<Response<ProtoBatchGetTenantStatusResponse>, Status> {
        self.validate_request_token(&request)?;

        let req = request.into_inner();

        let mut statuses = std::collections::HashMap::new();
        let mut cache_miss_ids = Vec::new();

        // 1. 批量查缓存，分离 cache hit 和 cache miss
        for tenant_id in &req.tenant_ids {
            if let Ok(Some(cached)) = self.tenant_cache.get_tenant_status(tenant_id).await {
                statuses.insert(
                    tenant_id.clone(),
                    ProtoGetTenantStatusResponse {
                        status: cached.status,
                        region_id: cached.region_id,
                        isolation_level: cached.isolation_level,
                        can_access: cached.can_access,
                    },
                );
            } else {
                cache_miss_ids.push(tenant_id.clone());
            }
        }

        // 2. 对 cache miss 的 ID 调用 find_by_ids 一次性查询
        if !cache_miss_ids.is_empty() {
            let tenant_ids: Vec<TenantId> = cache_miss_ids
                .iter()
                .filter_map(|id| id.parse::<TenantId>().ok())
                .collect();

            if let Ok(tenants) = self.tenant_repo.find_by_ids(&tenant_ids).await {
                for tenant in tenants {
                    let tid = tenant.id.to_string();
                    let status_str = tenant.status.to_string();
                    let region_id = tenant.region_id.to_string();
                    let isolation_level = tenant.isolation_level.to_string();
                    let can_access = tenant.can_access();

                    // 3. 写入缓存
                    let cached_status = CachedTenantStatus {
                        status: status_str.clone(),
                        region_id: region_id.clone(),
                        isolation_level: isolation_level.clone(),
                        can_access,
                    };
                    let _ = self.tenant_cache.cache_tenant_status(&tid, &cached_status).await;

                    statuses.insert(
                        tid,
                        ProtoGetTenantStatusResponse {
                            status: status_str,
                            region_id,
                            isolation_level,
                            can_access,
                        },
                    );
                }
            }
        }

        Ok(Response::new(ProtoBatchGetTenantStatusResponse { statuses }))
    }

    // ========== 租户管理员 ==========

    async fn add_tenant_admin(
        &self,
        request: Request<AddTenantAdminRequest>,
    ) -> Result<Response<ProtoAddTenantAdminResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant_admin:create")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = AddTenantAdminCommand {
            tenant_id: req.tenant_id,
            user_id: req.user_id,
            role: req.role,
            invited_by: if req.invited_by.is_empty() {
                None
            } else {
                Some(req.invited_by)
            },
        };

        let handler = AddTenantAdminHandler::new(self.uow_factory.clone());
        let result = handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to add tenant admin: {}", e))
        })?;

        Ok(Response::new(ProtoAddTenantAdminResponse { id: result.id }))
    }

    async fn remove_tenant_admin(
        &self,
        request: Request<RemoveTenantAdminRequest>,
    ) -> Result<Response<ProtoRemoveTenantAdminResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant_admin:delete")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = RemoveTenantAdminCommand {
            tenant_id: req.tenant_id,
            user_id: req.user_id,
        };

        let handler = RemoveTenantAdminHandler::new(self.uow_factory.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to remove tenant admin: {}", e))
        })?;

        Ok(Response::new(ProtoRemoveTenantAdminResponse { success: true }))
    }

    async fn update_tenant_admin_role(
        &self,
        request: Request<UpdateTenantAdminRoleRequest>,
    ) -> Result<Response<ProtoUpdateTenantAdminRoleResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant_admin:update")?;

        let req = request.into_inner();
        self.require_tenant_operable(&req.tenant_id).await?;

        let command = UpdateTenantAdminRoleCommand {
            tenant_id: req.tenant_id,
            user_id: req.user_id,
            new_role: req.new_role,
        };

        let handler = UpdateTenantAdminRoleHandler::new(self.uow_factory.clone());
        handler.handle(command).await.map_err(|e| {
            Status::internal(format!("Failed to update tenant admin role: {}", e))
        })?;

        Ok(Response::new(ProtoUpdateTenantAdminRoleResponse { success: true }))
    }

    async fn get_tenant_admin(
        &self,
        request: Request<GetTenantAdminRequest>,
    ) -> Result<Response<ProtoGetTenantAdminResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant_admin:read")?;

        let req = request.into_inner();

        let query = GetTenantAdminQuery {
            tenant_id: req.tenant_id,
            user_id: req.user_id,
        };

        let handler = GetTenantAdminHandler::new(self.admin_repo.clone());
        let dto = handler.handle(query).await.map_err(|e| {
            Status::not_found(format!("Tenant admin not found: {}", e))
        })?;

        let admin = ProtoTenantAdmin {
            id: dto.id,
            tenant_id: dto.tenant_id,
            user_id: dto.user_id,
            role: dto.role,
            invited_by: dto.invited_by.unwrap_or_default(),
            invited_at: Some(to_timestamp(dto.invited_at)),
            is_active: dto.is_active,
            audit_info: Some(to_audit_info(dto.created_at, None, dto.updated_at, None)),
        };

        Ok(Response::new(ProtoGetTenantAdminResponse {
            admin: Some(admin),
        }))
    }

    async fn list_tenant_admins(
        &self,
        request: Request<ListTenantAdminsRequest>,
    ) -> Result<Response<ProtoListTenantAdminsResponse>, Status> {
        let claims = self.validate_request_token(&request)?;
        Self::require_permission(&claims, "tenant_admin:read")?;

        let req = request.into_inner();

        let query = ListTenantAdminsQuery {
            tenant_id: req.tenant_id,
            page: req.page,
            page_size: req.page_size,
        };

        let handler = ListTenantAdminsHandler::new(self.admin_repo.clone());
        let result = handler.handle(query).await.map_err(|e| {
            Status::internal(format!("Failed to list tenant admins: {}", e))
        })?;

        let items = result
            .items
            .into_iter()
            .map(|dto| ProtoTenantAdmin {
                id: dto.id,
                tenant_id: dto.tenant_id,
                user_id: dto.user_id,
                role: dto.role,
                invited_by: dto.invited_by.unwrap_or_default(),
                invited_at: Some(to_timestamp(dto.invited_at)),
                is_active: dto.is_active,
                audit_info: Some(to_audit_info(dto.created_at, None, dto.updated_at, None)),
            })
            .collect();

        Ok(Response::new(ProtoListTenantAdminsResponse {
            items,
            total_count: result.total_count,
        }))
    }
}
