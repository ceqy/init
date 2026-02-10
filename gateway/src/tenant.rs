//! 租户管理 REST API

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::grpc::{tenant::*, GrpcClients};

/// 将 prost Timestamp 转换为 ISO 8601 字符串
fn timestamp_to_string(ts: Option<prost_types::Timestamp>) -> Option<String> {
    ts.map(|t| {
        chrono::DateTime::from_timestamp(t.seconds, t.nanos as u32)
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default()
    })
}

/// 将 Tenant proto 转换为 JSON Value
fn tenant_to_json(tenant: Option<Tenant>) -> serde_json::Value {
    match tenant {
        Some(t) => json!({
            "id": t.id,
            "slug": t.slug,
            "domain": t.domain,
            "name": t.name,
            "description": t.description,
            "email": t.email,
            "phone": t.phone,
            "parent_tenant_id": t.parent_tenant_id,
            "hierarchy_level": t.hierarchy_level,
            "region_id": t.region_id,
            "isolation_level": t.isolation_level,
            "status": t.status,
            "trial_start_date": timestamp_to_string(t.trial_start_date),
            "trial_end_date": timestamp_to_string(t.trial_end_date),
            "audit_info": t.audit_info.map(|a| json!({
                "created_at": timestamp_to_string(a.created_at),
                "created_by": a.created_by,
                "updated_at": timestamp_to_string(a.updated_at),
                "updated_by": a.updated_by,
            }))
        }),
        None => json!(null),
    }
}

/// 将 Subscription proto 转换为 JSON Value
fn subscription_to_json(sub: Option<Subscription>) -> serde_json::Value {
    match sub {
        Some(s) => json!({
            "id": s.id,
            "tenant_id": s.tenant_id,
            "plan_id": s.plan_id,
            "billing_cycle": s.billing_cycle,
            "current_period_start": timestamp_to_string(s.current_period_start),
            "current_period_end": timestamp_to_string(s.current_period_end),
            "stripe_customer_id": s.stripe_customer_id,
            "status": s.status,
            "audit_info": s.audit_info.map(|a| json!({
                "created_at": timestamp_to_string(a.created_at),
                "created_by": a.created_by,
                "updated_at": timestamp_to_string(a.updated_at),
                "updated_by": a.updated_by,
            }))
        }),
        None => json!(null),
    }
}

/// 将 TenantQuota proto 转换为 JSON Value
fn quota_to_json(quota: Option<TenantQuota>) -> serde_json::Value {
    match quota {
        Some(q) => json!({
            "id": q.id,
            "tenant_id": q.tenant_id,
            "quota_key": q.quota_key,
            "limit_value": q.limit_value,
            "current_usage": q.current_usage,
            "reset_period": q.reset_period,
            "last_reset_at": timestamp_to_string(q.last_reset_at),
            "audit_info": q.audit_info.map(|a| json!({
                "created_at": timestamp_to_string(a.created_at),
                "created_by": a.created_by,
                "updated_at": timestamp_to_string(a.updated_at),
                "updated_by": a.updated_by,
            }))
        }),
        None => json!(null),
    }
}

/// 将 FeatureFlag proto 转换为 JSON Value
fn feature_flag_to_json(flag: Option<FeatureFlag>) -> serde_json::Value {
    match flag {
        Some(f) => json!({
            "id": f.id,
            "tenant_id": f.tenant_id,
            "feature_key": f.feature_key,
            "enabled": f.enabled,
            "config": f.config,
            "audit_info": f.audit_info.map(|a| json!({
                "created_at": timestamp_to_string(a.created_at),
                "created_by": a.created_by,
                "updated_at": timestamp_to_string(a.updated_at),
                "updated_by": a.updated_by,
            }))
        }),
        None => json!(null),
    }
}

/// 将 TenantConfig proto 转换为 JSON Value
fn config_to_json(config: Option<TenantConfig>) -> serde_json::Value {
    match config {
        Some(c) => json!({
            "id": c.id,
            "tenant_id": c.tenant_id,
            "config_type": c.config_type,
            "config_data": c.config_data,
            "audit_info": c.audit_info.map(|a| json!({
                "created_at": timestamp_to_string(a.created_at),
                "created_by": a.created_by,
                "updated_at": timestamp_to_string(a.updated_at),
                "updated_by": a.updated_by,
            }))
        }),
        None => json!(null),
    }
}


/// 租户路由
pub fn tenant_routes() -> Router<GrpcClients> {
    Router::new()
        // 静态路由（必须在动态路由之前）
        .route("/tenants", post(create_tenant).get(list_tenants))
        .route("/tenants/batch-status", post(batch_get_tenant_status))
        // 动态路由 - 租户 CRUD
        .route(
            "/tenants/{id}",
            get(get_tenant).put(update_tenant).delete(delete_tenant),
        )
        // 租户生命周期
        .route("/tenants/{id}/activate", post(activate_tenant))
        .route("/tenants/{id}/suspend", post(suspend_tenant))
        .route("/tenants/{id}/trial", post(start_trial))
        // 订阅管理
        .route(
            "/tenants/{id}/subscription",
            post(create_subscription).get(get_subscription),
        )
        .route("/tenants/{id}/subscription/upgrade", post(upgrade_subscription))
        .route("/tenants/{id}/subscription/downgrade", post(downgrade_subscription))
        // 配额管理 - 静态路由在动态路由之前
        .route("/tenants/{id}/quotas/check", post(check_quota))
        .route("/tenants/{id}/quotas/update", post(update_quota))
        .route("/tenants/{id}/quotas", get(list_quotas))
        .route("/tenants/{id}/quotas/{key}", get(get_quota))
        // 特性开关 - 静态路由在动态路由之前
        .route("/tenants/{id}/features/check", post(check_feature))
        .route("/tenants/{id}/features/{key}/toggle", post(toggle_feature))
        .route("/tenants/{id}/features/{key}", get(get_feature_flag))
        // 租户配置
        .route("/tenants/{id}/config", post(update_config))
        .route("/tenants/{id}/config/{config_type}", get(get_config))
        // 跨服务集成
        .route("/tenants/{id}/status", get(get_tenant_status))
}

// ========== 请求/响应结构 ==========

#[derive(Debug, Deserialize)]
struct CreateTenantReq {
    slug: String,
    name: String,
    email: String,
    region_id: String,
    isolation_level: String,
    parent_tenant_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UpdateTenantReq {
    name: String,
    description: Option<String>,
    phone: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SuspendTenantReq {
    reason: String,
}

#[derive(Debug, Deserialize)]
struct StartTrialReq {
    trial_days: i32,
}

#[derive(Debug, Deserialize)]
struct CreateSubscriptionReq {
    plan_id: String,
    billing_cycle: String,
}

#[derive(Debug, Deserialize)]
struct UpgradeSubscriptionReq {
    new_plan_id: String,
}

#[derive(Debug, Deserialize)]
struct CheckQuotaReq {
    quota_key: String,
    amount: i64,
}

#[derive(Debug, Deserialize)]
struct UpdateQuotaReq {
    quota_key: String,
    amount: i64,
}

#[derive(Debug, Deserialize)]
struct CheckFeatureReq {
    feature_key: String,
}

#[derive(Debug, Deserialize)]
struct ToggleFeatureReq {
    enabled: bool,
}

#[derive(Debug, Deserialize)]
struct UpdateConfigReq {
    config_type: String,
    config_data: String,
}

#[derive(Debug, Deserialize)]
struct BatchStatusReq {
    tenant_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    status: Option<String>,
    region_id: Option<String>,
    page: Option<i32>,
    page_size: Option<i32>,
}

// ========== 处理器 ==========

/// 创建租户
async fn create_tenant(
    State(clients): State<GrpcClients>,
    Json(req): Json<CreateTenantReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(CreateTenantRequest {
        slug: req.slug,
        name: req.name,
        email: req.email,
        region_id: req.region_id,
        isolation_level: req.isolation_level,
        parent_tenant_id: req.parent_tenant_id.unwrap_or_default(),
    });

    match client.create_tenant(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok((StatusCode::CREATED, Json(json!({ "id": resp.id }))))
        }
        Err(e) => {
            tracing::error!("Failed to create tenant: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 获取租户
async fn get_tenant(
    State(clients): State<GrpcClients>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(GetTenantRequest { id });

    match client.get_tenant(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({
                "tenant": tenant_to_json(resp.tenant)
            })))
        }
        Err(e) => {
            tracing::error!("Failed to get tenant: {}", e);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

/// 更新租户
async fn update_tenant(
    State(clients): State<GrpcClients>,
    Path(id): Path<String>,
    Json(req): Json<UpdateTenantReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(UpdateTenantRequest {
        id,
        name: req.name,
        description: req.description.unwrap_or_default(),
        phone: req.phone.unwrap_or_default(),
    });

    match client.update_tenant(request).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to update tenant: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 删除租户
async fn delete_tenant(
    State(clients): State<GrpcClients>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(DeleteTenantRequest { id });

    match client.delete_tenant(request).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to delete tenant: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 列表查询租户
async fn list_tenants(
    State(clients): State<GrpcClients>,
    Query(query): Query<ListQuery>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(ListTenantsRequest {
        status: query.status.unwrap_or_default(),
        region_id: query.region_id.unwrap_or_default(),
        page: query.page.unwrap_or(1),
        page_size: query.page_size.unwrap_or(20),
    });

    match client.list_tenants(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            let items: Vec<_> = resp.items.into_iter().map(|t| tenant_to_json(Some(t))).collect();
            Ok(Json(json!({
                "items": items,
                "total_count": resp.total_count
            })))
        }
        Err(e) => {
            tracing::error!("Failed to list tenants: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 激活租户
async fn activate_tenant(
    State(clients): State<GrpcClients>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(ActivateTenantRequest { id });

    match client.activate_tenant(request).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to activate tenant: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 暂停租户
async fn suspend_tenant(
    State(clients): State<GrpcClients>,
    Path(id): Path<String>,
    Json(req): Json<SuspendTenantReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(SuspendTenantRequest {
        id,
        reason: req.reason,
    });

    match client.suspend_tenant(request).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to suspend tenant: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 开始试用
async fn start_trial(
    State(clients): State<GrpcClients>,
    Path(id): Path<String>,
    Json(req): Json<StartTrialReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(StartTrialRequest {
        id,
        trial_days: req.trial_days,
    });

    match client.start_trial(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({
                "success": resp.success,
                "trial_end_date": timestamp_to_string(resp.trial_end_date)
            })))
        }
        Err(e) => {
            tracing::error!("Failed to start trial: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 创建订阅
async fn create_subscription(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
    Json(req): Json<CreateSubscriptionReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(CreateSubscriptionRequest {
        tenant_id,
        plan_id: req.plan_id,
        billing_cycle: req.billing_cycle,
    });

    match client.create_subscription(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok((StatusCode::CREATED, Json(json!({ "id": resp.id }))))
        }
        Err(e) => {
            tracing::error!("Failed to create subscription: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 获取订阅
async fn get_subscription(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(GetSubscriptionRequest { tenant_id });

    match client.get_subscription(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({ "subscription": subscription_to_json(resp.subscription) })))
        }
        Err(e) => {
            tracing::error!("Failed to get subscription: {}", e);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

/// 升级订阅
async fn upgrade_subscription(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
    Json(req): Json<UpgradeSubscriptionReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(UpgradeSubscriptionRequest {
        tenant_id,
        new_plan_id: req.new_plan_id,
    });

    match client.upgrade_subscription(request).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to upgrade subscription: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 降级订阅
async fn downgrade_subscription(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
    Json(req): Json<UpgradeSubscriptionReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(DowngradeSubscriptionRequest {
        tenant_id,
        new_plan_id: req.new_plan_id,
    });

    match client.downgrade_subscription(request).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to downgrade subscription: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 检查配额
async fn check_quota(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
    Json(req): Json<CheckQuotaReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(CheckQuotaRequest {
        tenant_id,
        quota_key: req.quota_key,
        amount: req.amount,
    });

    match client.check_quota(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({
                "allowed": resp.allowed,
                "limit": resp.limit,
                "current_usage": resp.current_usage,
                "available": resp.available
            })))
        }
        Err(e) => {
            tracing::error!("Failed to check quota: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 更新配额
async fn update_quota(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
    Json(req): Json<UpdateQuotaReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(UpdateQuotaRequest {
        tenant_id,
        quota_key: req.quota_key,
        amount: req.amount,
    });

    match client.update_quota(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({
                "success": resp.success,
                "new_usage": resp.new_usage
            })))
        }
        Err(e) => {
            tracing::error!("Failed to update quota: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 获取配额
async fn get_quota(
    State(clients): State<GrpcClients>,
    Path((tenant_id, key)): Path<(String, String)>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(GetQuotaRequest {
        tenant_id,
        quota_key: key,
    });

    match client.get_quota(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({ "quota": quota_to_json(resp.quota) })))
        }
        Err(e) => {
            tracing::error!("Failed to get quota: {}", e);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

/// 列表查询配额
async fn list_quotas(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(ListQuotasRequest { tenant_id });

    match client.list_quotas(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            let items: Vec<_> = resp.items.into_iter().map(|q| quota_to_json(Some(q))).collect();
            Ok(Json(json!({ "items": items })))
        }
        Err(e) => {
            tracing::error!("Failed to list quotas: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 检查特性
async fn check_feature(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
    Json(req): Json<CheckFeatureReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(CheckFeatureEnabledRequest {
        tenant_id,
        feature_key: req.feature_key,
    });

    match client.check_feature_enabled(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({
                "enabled": resp.enabled,
                "config": resp.config
            })))
        }
        Err(e) => {
            tracing::error!("Failed to check feature: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 获取特性开关
async fn get_feature_flag(
    State(clients): State<GrpcClients>,
    Path((tenant_id, key)): Path<(String, String)>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(GetFeatureFlagRequest {
        tenant_id,
        feature_key: key,
    });

    match client.get_feature_flag(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({ "feature_flag": feature_flag_to_json(resp.feature_flag) })))
        }
        Err(e) => {
            tracing::error!("Failed to get feature flag: {}", e);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

/// 切换特性
async fn toggle_feature(
    State(clients): State<GrpcClients>,
    Path((tenant_id, key)): Path<(String, String)>,
    Json(req): Json<ToggleFeatureReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(ToggleFeatureRequest {
        tenant_id,
        feature_key: key,
        enabled: req.enabled,
    });

    match client.toggle_feature(request).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to toggle feature: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 获取配置
async fn get_config(
    State(clients): State<GrpcClients>,
    Path((tenant_id, config_type)): Path<(String, String)>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(GetConfigRequest {
        tenant_id,
        config_type,
    });

    match client.get_config(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({ "config": config_to_json(resp.config) })))
        }
        Err(e) => {
            tracing::error!("Failed to get config: {}", e);
            Err(StatusCode::NOT_FOUND)
        }
    }
}

/// 更新配置
async fn update_config(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
    Json(req): Json<UpdateConfigReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(UpdateConfigRequest {
        tenant_id,
        config_type: req.config_type,
        config_data: req.config_data,
    });

    match client.update_config(request).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => {
            tracing::error!("Failed to update config: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 获取租户状态
async fn get_tenant_status(
    State(clients): State<GrpcClients>,
    Path(tenant_id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(GetTenantStatusRequest { tenant_id });

    match client.get_tenant_status(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({
                "status": resp.status,
                "region_id": resp.region_id,
                "isolation_level": resp.isolation_level,
                "can_access": resp.can_access
            })))
        }
        Err(e) => {
            tracing::error!("Failed to get tenant status: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// 批量获取租户状态
async fn batch_get_tenant_status(
    State(clients): State<GrpcClients>,
    Json(req): Json<BatchStatusReq>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut client = clients.tenant.clone();

    let request = tonic::Request::new(BatchGetTenantStatusRequest {
        tenant_ids: req.tenant_ids,
    });

    match client.batch_get_tenant_status(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            Ok(Json(json!({ "statuses": resp.statuses })))
        }
        Err(e) => {
            tracing::error!("Failed to batch get tenant status: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use auth_core::TokenService;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        middleware as axum_middleware,
    };
    use crate::grpc::{
        audit::audit_service_client::AuditServiceClient,
        auth::auth_service_client::AuthServiceClient,
        tenant::tenant_service_client::TenantServiceClient,
        user::user_service_client::UserServiceClient,
    };
    use crate::middleware;
    use common::{TenantId, UserId};
    use tonic::transport::Channel;
    use tower::ServiceExt;

    /// 创建测试用的 gRPC 客户端（懒连接，不需要真实服务）
    fn create_test_grpc_clients() -> GrpcClients {
        let channel = Channel::from_static("http://[::1]:50052").connect_lazy();
        GrpcClients {
            auth: AuthServiceClient::new(channel.clone()),
            user: UserServiceClient::new(channel.clone()),
            tenant: TenantServiceClient::new(channel.clone()),
            audit: AuditServiceClient::new(channel),
        }
    }

    /// 创建测试用的 TokenService
    fn create_test_token_service() -> TokenService {
        TokenService::new(
            "test_secret_at_least_32_characters_long",
            3600,
            3600,
            "test-issuer".to_string(),
            "test-audience".to_string(),
        )
    }

    /// 创建带认证中间件的租户路由（用于测试认证）
    fn create_protected_tenant_routes() -> Router {
        let grpc_clients = create_test_grpc_clients();
        let token_service = create_test_token_service();

        tenant_routes()
            .layer(axum_middleware::from_fn_with_state(
                token_service,
                middleware::auth_middleware,
            ))
            .with_state(grpc_clients)
    }

    /// 创建不带认证中间件的租户路由（用于测试路由本身）
    fn create_unprotected_tenant_routes() -> Router {
        let grpc_clients = create_test_grpc_clients();
        tenant_routes().with_state(grpc_clients)
    }

    /// 生成有效的测试 JWT token
    fn generate_test_token() -> String {
        let token_service = create_test_token_service();
        let user_id = UserId::new();
        let tenant_id = TenantId::new();
        token_service
            .generate_access_token(
                &user_id,
                &tenant_id,
                vec!["tenant:read".to_string(), "tenant:write".to_string()],
                vec!["admin".to_string()],
            )
            .expect("Failed to generate test token")
    }

    // ========== 认证测试 ==========

    #[tokio::test]
    async fn test_tenant_api_requires_auth_list() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .uri("/tenants")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_requires_auth_get() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .uri("/tenants/some-tenant-id")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_requires_auth_create() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .method("POST")
            .uri("/tenants")
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{"slug":"test","name":"Test","email":"test@test.com","region_id":"cn","isolation_level":"shared"}"#))
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_requires_auth_delete() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .method("DELETE")
            .uri("/tenants/some-tenant-id")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_requires_auth_subscription() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .uri("/tenants/some-tenant-id/subscription")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_requires_auth_quotas() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .uri("/tenants/some-tenant-id/quotas")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_requires_auth_status() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .uri("/tenants/some-tenant-id/status")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    // ========== 有效 Token 测试 ==========

    #[tokio::test]
    async fn test_tenant_api_with_valid_token_list() {
        let app = create_protected_tenant_routes();
        let token = generate_test_token();

        let req = Request::builder()
            .uri("/tenants")
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // 有效 token 应该通过认证，但因为没有真实 gRPC 服务会返回 500
        // 重要的是不返回 401
        assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_with_valid_token_get() {
        let app = create_protected_tenant_routes();
        let token = generate_test_token();

        let req = Request::builder()
            .uri("/tenants/test-tenant-id")
            .header("Authorization", format!("Bearer {}", token))
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_with_valid_token_create() {
        let app = create_protected_tenant_routes();
        let token = generate_test_token();

        let req = Request::builder()
            .method("POST")
            .uri("/tenants")
            .header("Authorization", format!("Bearer {}", token))
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{"slug":"test","name":"Test","email":"test@test.com","region_id":"cn","isolation_level":"shared"}"#))
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
    }

    // ========== 无效 Token 测试 ==========

    #[tokio::test]
    async fn test_tenant_api_with_invalid_token() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .uri("/tenants")
            .header("Authorization", "Bearer invalid-token")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_tenant_api_with_malformed_auth_header() {
        let app = create_protected_tenant_routes();

        let req = Request::builder()
            .uri("/tenants")
            .header("Authorization", "NotBearer token")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    // ========== 请求体验证测试 ==========

    #[tokio::test]
    async fn test_create_tenant_missing_required_fields() {
        let app = create_unprotected_tenant_routes();

        // 缺少必填字段
        let req = Request::builder()
            .method("POST")
            .uri("/tenants")
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{"slug":"test"}"#))
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // 应该返回 422 (Unprocessable Entity) 或 400 (Bad Request)
        assert!(
            response.status() == StatusCode::UNPROCESSABLE_ENTITY
                || response.status() == StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn test_create_tenant_invalid_json() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("POST")
            .uri("/tenants")
            .header("Content-Type", "application/json")
            .body(Body::from("not valid json"))
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert!(
            response.status() == StatusCode::UNPROCESSABLE_ENTITY
                || response.status() == StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn test_update_tenant_missing_required_fields() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("PUT")
            .uri("/tenants/test-id")
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{}"#))
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert!(
            response.status() == StatusCode::UNPROCESSABLE_ENTITY
                || response.status() == StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn test_suspend_tenant_missing_reason() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("POST")
            .uri("/tenants/test-id/suspend")
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{}"#))
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert!(
            response.status() == StatusCode::UNPROCESSABLE_ENTITY
                || response.status() == StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn test_check_quota_missing_fields() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("POST")
            .uri("/tenants/test-id/quotas/check")
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{"quota_key":"users"}"#))
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // 缺少 amount 字段
        assert!(
            response.status() == StatusCode::UNPROCESSABLE_ENTITY
                || response.status() == StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn test_batch_status_empty_array() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("POST")
            .uri("/tenants/batch-status")
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{"tenant_ids":[]}"#))
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // 空数组是有效的 JSON，应该通过验证（但 gRPC 调用会失败）
        assert_ne!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_ne!(response.status(), StatusCode::BAD_REQUEST);
    }

    // ========== 路由测试 ==========

    #[tokio::test]
    async fn test_tenant_routes_exist_list() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("GET")
            .uri("/tenants")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // 路由存在，但 gRPC 调用会失败，所以不是 404
        assert_ne!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_tenant_routes_exist_get() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("GET")
            .uri("/tenants/test-id")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // 路由存在，但 gRPC 调用会失败，GET 处理器返回 404（资源未找到）
        // 关键是不返回 405（方法不允许）
        assert_ne!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn test_tenant_routes_exist_subscription() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("GET")
            .uri("/tenants/test-id/subscription")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // GET 处理器在 gRPC 失败时返回 404，检查不是 405 即可
        assert_ne!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn test_tenant_routes_exist_quotas() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("GET")
            .uri("/tenants/test-id/quotas")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_ne!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_tenant_routes_exist_quota_by_key() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("GET")
            .uri("/tenants/test-id/quotas/users")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // GET 处理器在 gRPC 失败时返回 404，检查不是 405 即可
        assert_ne!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn test_tenant_routes_exist_feature() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("GET")
            .uri("/tenants/test-id/features/advanced")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // GET 处理器在 gRPC 失败时返回 404，检查不是 405 即可
        assert_ne!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn test_tenant_routes_exist_config() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("GET")
            .uri("/tenants/test-id/config/branding")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        // GET 处理器在 gRPC 失败时返回 404，检查不是 405 即可
        assert_ne!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn test_tenant_routes_exist_status() {
        let app = create_unprotected_tenant_routes();

        let req = Request::builder()
            .method("GET")
            .uri("/tenants/test-id/status")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_ne!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_tenant_post_routes_exist() {
        let app = create_unprotected_tenant_routes();

        let routes = vec![
            ("/tenants", r#"{"slug":"t","name":"T","email":"t@t.com","region_id":"cn","isolation_level":"shared"}"#),
            ("/tenants/test-id/activate", "{}"),
            ("/tenants/test-id/suspend", r#"{"reason":"test"}"#),
            ("/tenants/test-id/trial", r#"{"trial_days":14}"#),
            ("/tenants/test-id/subscription", r#"{"plan_id":"pro","billing_cycle":"monthly"}"#),
            ("/tenants/test-id/subscription/upgrade", r#"{"new_plan_id":"enterprise"}"#),
            ("/tenants/test-id/subscription/downgrade", r#"{"new_plan_id":"basic"}"#),
            ("/tenants/test-id/quotas/check", r#"{"quota_key":"users","amount":1}"#),
            ("/tenants/test-id/quotas/update", r#"{"quota_key":"users","amount":1}"#),
            ("/tenants/test-id/features/check", r#"{"feature_key":"advanced"}"#),
            ("/tenants/test-id/features/advanced/toggle", r#"{"enabled":true}"#),
            ("/tenants/test-id/config", r#"{"config_type":"branding","config_data":"{}"}"#),
            ("/tenants/batch-status", r#"{"tenant_ids":["id1"]}"#),
        ];

        for (uri, body) in routes {
            let req = Request::builder()
                .method("POST")
                .uri(uri)
                .header("Content-Type", "application/json")
                .body(Body::from(body))
                .unwrap();

            let response = app.clone().oneshot(req).await.unwrap();
            assert_ne!(
                response.status(),
                StatusCode::NOT_FOUND,
                "Route POST {} should exist",
                uri
            );
            // 也不应该是 405 Method Not Allowed
            assert_ne!(
                response.status(),
                StatusCode::METHOD_NOT_ALLOWED,
                "Route POST {} should allow POST method",
                uri
            );
        }
    }

    #[tokio::test]
    async fn test_tenant_put_delete_routes_exist() {
        let app = create_unprotected_tenant_routes();

        // PUT 更新租户
        let req = Request::builder()
            .method("PUT")
            .uri("/tenants/test-id")
            .header("Content-Type", "application/json")
            .body(Body::from(r#"{"name":"Updated"}"#))
            .unwrap();

        let response = app.clone().oneshot(req).await.unwrap();
        assert_ne!(response.status(), StatusCode::NOT_FOUND);
        assert_ne!(response.status(), StatusCode::METHOD_NOT_ALLOWED);

        // DELETE 删除租户
        let req = Request::builder()
            .method("DELETE")
            .uri("/tenants/test-id")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(req).await.unwrap();
        assert_ne!(response.status(), StatusCode::NOT_FOUND);
        assert_ne!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    // ========== 辅助函数测试 ==========

    #[test]
    fn test_timestamp_to_string_none() {
        assert_eq!(timestamp_to_string(None), None);
    }

    #[test]
    fn test_timestamp_to_string_valid() {
        let ts = prost_types::Timestamp {
            seconds: 1704067200, // 2024-01-01 00:00:00 UTC
            nanos: 0,
        };
        let result = timestamp_to_string(Some(ts));
        assert!(result.is_some());
        assert!(result.unwrap().contains("2024-01-01"));
    }

    #[test]
    fn test_tenant_to_json_none() {
        let result = tenant_to_json(None);
        assert!(result.is_null());
    }

    #[test]
    fn test_tenant_to_json_some() {
        let tenant = Tenant {
            id: "test-id".to_string(),
            slug: "test-slug".to_string(),
            domain: "test.example.com".to_string(),
            name: "Test Tenant".to_string(),
            description: "A test tenant".to_string(),
            email: "test@example.com".to_string(),
            phone: "123456789".to_string(),
            parent_tenant_id: "".to_string(),
            hierarchy_level: 0,
            region_id: "cn".to_string(),
            isolation_level: "shared".to_string(),
            status: "active".to_string(),
            trial_start_date: None,
            trial_end_date: None,
            audit_info: None,
        };
        let result = tenant_to_json(Some(tenant));
        assert_eq!(result["id"], "test-id");
        assert_eq!(result["slug"], "test-slug");
        assert_eq!(result["name"], "Test Tenant");
        assert_eq!(result["status"], "active");
    }

    #[test]
    fn test_subscription_to_json_none() {
        let result = subscription_to_json(None);
        assert!(result.is_null());
    }

    #[test]
    fn test_quota_to_json_none() {
        let result = quota_to_json(None);
        assert!(result.is_null());
    }

    #[test]
    fn test_feature_flag_to_json_none() {
        let result = feature_flag_to_json(None);
        assert!(result.is_null());
    }

    #[test]
    fn test_config_to_json_none() {
        let result = config_to_json(None);
        assert!(result.is_null());
    }
}
