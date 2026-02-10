// services/iam-tenant/src/domain/entities/tenant_admin.rs

use chrono::{DateTime, Utc};
use common::AuditInfo;
use domain_core::{AggregateRoot, Entity};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::TenantId;

// ============================================================
// 聚合根定义
// ============================================================

/// 租户管理员聚合根
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantAdmin {
    // 标识
    pub id: TenantAdminId,
    pub tenant_id: TenantId,
    pub user_id: Uuid,

    // 角色
    pub role: AdminRole,

    // 邀请信息
    pub invited_by: Option<Uuid>,
    pub invited_at: DateTime<Utc>,

    // 状态
    pub is_active: bool,

    // 审计信息
    pub audit_info: AuditInfo,
}

#[allow(dead_code)]
impl TenantAdmin {
    // ========================================================
    // 工厂方法
    // ========================================================

    /// 创建新的租户管理员
    pub fn new(
        tenant_id: TenantId,
        user_id: Uuid,
        role: AdminRole,
        invited_by: Option<Uuid>,
    ) -> Result<Self, TenantAdminError> {
        let id = TenantAdminId::new();

        Ok(Self {
            id,
            tenant_id,
            user_id,
            role,
            invited_by,
            invited_at: Utc::now(),
            is_active: true,
            audit_info: AuditInfo::default(),
        })
    }

    // ========================================================
    // 业务方法
    // ========================================================

    /// 转移所有权
    pub fn transfer_ownership(&mut self) -> Result<(), TenantAdminError> {
        if self.role != AdminRole::Owner {
            return Err(TenantAdminError::NotOwner);
        }

        // 降级为 Admin
        self.role = AdminRole::Admin;
        Ok(())
    }

    /// 提升为所有者
    pub fn promote_to_owner(&mut self) -> Result<(), TenantAdminError> {
        if self.role == AdminRole::Owner {
            return Err(TenantAdminError::AlreadyOwner);
        }

        self.role = AdminRole::Owner;
        Ok(())
    }

    /// 更改角色
    pub fn change_role(&mut self, new_role: AdminRole) -> Result<(), TenantAdminError> {
        if self.role == AdminRole::Owner && new_role != AdminRole::Owner {
            return Err(TenantAdminError::CannotDemoteOwner);
        }

        self.role = new_role;
        Ok(())
    }

    /// 停用管理员
    pub fn deactivate(&mut self) -> Result<(), TenantAdminError> {
        if self.role == AdminRole::Owner {
            return Err(TenantAdminError::CannotDeactivateOwner);
        }

        self.is_active = false;
        Ok(())
    }

    /// 激活管理员
    pub fn activate(&mut self) {
        self.is_active = true;
    }

    // ========================================================
    // 状态检查
    // ========================================================

    pub fn is_owner(&self) -> bool {
        self.role == AdminRole::Owner
    }

    pub fn can_manage_admins(&self) -> bool {
        matches!(self.role, AdminRole::Owner | AdminRole::Admin)
    }

    pub fn can_manage_billing(&self) -> bool {
        matches!(
            self.role,
            AdminRole::Owner | AdminRole::Admin | AdminRole::BillingAdmin
        )
    }
}

// ============================================================
// Entity Trait 实现
// ============================================================

impl Entity for TenantAdmin {
    type Id = TenantAdminId;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}

impl AggregateRoot for TenantAdmin {
    fn audit_info(&self) -> &AuditInfo {
        &self.audit_info
    }

    fn audit_info_mut(&mut self) -> &mut AuditInfo {
        &mut self.audit_info
    }
}

// ============================================================
// 实体 ID
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TenantAdminId(pub Uuid);

impl TenantAdminId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl Default for TenantAdminId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TenantAdminId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ============================================================
// 管理员角色枚举
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdminRole {
    Owner,        // 所有者 - 完全控制
    Admin,        // 管理员 - 管理权限
    BillingAdmin, // 计费管理员 - 仅计费权限
}

impl std::fmt::Display for AdminRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Owner => write!(f, "Owner"),
            Self::Admin => write!(f, "Admin"),
            Self::BillingAdmin => write!(f, "BillingAdmin"),
        }
    }
}

impl std::str::FromStr for AdminRole {
    type Err = TenantAdminError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Owner" => Ok(Self::Owner),
            "Admin" => Ok(Self::Admin),
            "BillingAdmin" => Ok(Self::BillingAdmin),
            _ => Err(TenantAdminError::Validation(format!(
                "Invalid role: {}",
                s
            ))),
        }
    }
}

// sqlx Type 实现 - 存储为字符串
impl sqlx::Type<sqlx::Postgres> for AdminRole {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <String as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for AdminRole {
    fn encode_by_ref(&self, buf: &mut sqlx::postgres::PgArgumentBuffer) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Send + Sync>> {
        <String as sqlx::Encode<sqlx::Postgres>>::encode_by_ref(&self.to_string(), buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for AdminRole {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <String as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        s.parse().map_err(|e: TenantAdminError| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
    }
}

// ============================================================
// 错误类型
// ============================================================

#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum TenantAdminError {
    #[error("Not an owner")]
    NotOwner,

    #[error("Already an owner")]
    AlreadyOwner,

    #[error("Cannot demote owner")]
    CannotDemoteOwner,

    #[error("Cannot deactivate owner")]
    CannotDeactivateOwner,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Business rule violation: {0}")]
    BusinessRule(String),
}

// ============================================================
// 单元测试
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_tenant_admin() {
        let result = TenantAdmin::new(
            TenantId::new(),
            Uuid::new_v4(),
            AdminRole::Admin,
            Some(Uuid::new_v4()),
        );

        assert!(result.is_ok());
        let admin = result.unwrap();
        assert_eq!(admin.role, AdminRole::Admin);
        assert!(admin.is_active);
    }

    #[test]
    fn test_transfer_ownership() {
        let mut admin = TenantAdmin::new(
            TenantId::new(),
            Uuid::new_v4(),
            AdminRole::Owner,
            None,
        )
        .unwrap();

        assert!(admin.transfer_ownership().is_ok());
        assert_eq!(admin.role, AdminRole::Admin);
    }

    #[test]
    fn test_cannot_deactivate_owner() {
        let mut admin = TenantAdmin::new(
            TenantId::new(),
            Uuid::new_v4(),
            AdminRole::Owner,
            None,
        )
        .unwrap();

        assert!(admin.deactivate().is_err());
    }

    #[test]
    fn test_role_permissions() {
        let owner = TenantAdmin::new(
            TenantId::new(),
            Uuid::new_v4(),
            AdminRole::Owner,
            None,
        )
        .unwrap();

        assert!(owner.is_owner());
        assert!(owner.can_manage_admins());
        assert!(owner.can_manage_billing());

        let billing_admin = TenantAdmin::new(
            TenantId::new(),
            Uuid::new_v4(),
            AdminRole::BillingAdmin,
            None,
        )
        .unwrap();

        assert!(!billing_admin.is_owner());
        assert!(!billing_admin.can_manage_admins());
        assert!(billing_admin.can_manage_billing());
    }
}
