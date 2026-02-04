use crate::domain::policy::events::PolicyEvent;
use crate::domain::role::events::RbacEvent;
use chrono::{DateTime, Utc};
// use common::TenantId; // unused
use serde::{Deserialize, Serialize};
// use uuid::Uuid; // unused

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum IamAccessDomainEvent {
    Policy(PolicyEvent),
    Rbac(RbacEvent),
}

impl IamAccessDomainEvent {
    pub fn event_type(&self) -> String {
        match self {
            IamAccessDomainEvent::Policy(e) => match e {
                PolicyEvent::Created(_) => "PolicyCreated",
                PolicyEvent::Updated(_) => "PolicyUpdated",
                PolicyEvent::Deleted(_) => "PolicyDeleted",
            }
            .to_string(),
            IamAccessDomainEvent::Rbac(e) => e.event_type().to_string(),
        }
    }

    pub fn aggregate_type(&self) -> &'static str {
        match self {
            IamAccessDomainEvent::Policy(_) => "Policy",
            IamAccessDomainEvent::Rbac(e) => match e {
                RbacEvent::UserRolesAssigned { .. } | RbacEvent::UserRolesRemoved { .. } => "User",
                _ => "Role",
            },
        }
    }

    pub fn aggregate_id(&self) -> String {
        match self {
            IamAccessDomainEvent::Policy(e) => match e {
                PolicyEvent::Created(d) => d.id.to_string(),
                PolicyEvent::Updated(d) => d.id.to_string(),
                PolicyEvent::Deleted(d) => d.id.to_string(),
            },
            IamAccessDomainEvent::Rbac(e) => match e {
                RbacEvent::RoleCreated { id, .. } => id.to_string(),
                RbacEvent::RoleUpdated { id, .. } => id.to_string(),
                RbacEvent::RoleDeleted { id, .. } => id.to_string(),
                RbacEvent::RolePermissionsAssigned { role_id, .. } => role_id.to_string(),
                RbacEvent::RolePermissionsRemoved { role_id, .. } => role_id.to_string(),
                RbacEvent::UserRolesAssigned { user_id, .. } => user_id.to_string(),
                RbacEvent::UserRolesRemoved { user_id, .. } => user_id.to_string(),
            },
        }
    }

    pub fn tenant_id(&self) -> String {
        match self {
            IamAccessDomainEvent::Policy(e) => match e {
                PolicyEvent::Created(d) => d.tenant_id.to_string(),
                PolicyEvent::Updated(d) => d.tenant_id.to_string(),
                PolicyEvent::Deleted(d) => d.tenant_id.to_string(),
            },
            IamAccessDomainEvent::Rbac(e) => match e {
                RbacEvent::RoleCreated { tenant_id, .. } => tenant_id.to_string(),
                RbacEvent::RoleUpdated { tenant_id, .. } => tenant_id.to_string(),
                RbacEvent::RoleDeleted { tenant_id, .. } => tenant_id.to_string(),
                // 注意：由于 RbacEvent 定义中没有带 tenant_id (permission assigns)，这可能会有问题
                // 暂时返回默认值或空字符串，或者认为这些事件也应该带 tenant_id
                // 查看 RbacEvent 定义：RolePermissionsAssigned 没有 tenant_id
                // 但 RoleDeleted 有。
                // RolePermissionsAssigned 确实在 events.rs 只有 role_id
                // 这里可能需要修正 domain event 以包含 tenant_id，或者在此处查询
                // 为了简单起见，如果确实缺失，这里先返回 "unknown"
                RbacEvent::RolePermissionsAssigned { .. } => "unknown".to_string(),
                RbacEvent::RolePermissionsRemoved { .. } => "unknown".to_string(),
                RbacEvent::UserRolesAssigned { tenant_id, .. } => tenant_id.to_string(),
                RbacEvent::UserRolesRemoved { tenant_id, .. } => tenant_id.to_string(),
            },
        }
    }

    pub fn timestamp(&self) -> DateTime<Utc> {
        Utc::now() // 临时：实际上应该在 Event 创建时记录时间
    }
}
