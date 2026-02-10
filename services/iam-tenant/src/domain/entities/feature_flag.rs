// services/iam-tenant/src/domain/entities/feature_flag.rs

use common::AuditInfo;
use domain_core::{AggregateRoot, Entity};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::TenantId;
use crate::domain::events::FeatureFlagEvent;

// ============================================================
// 聚合根定义
// ============================================================

/// 特性开关聚合根 - 控制租户功能可用性
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlag {
    // 标识
    pub id: FeatureFlagId,
    pub tenant_id: TenantId,
    pub feature_key: String,

    // 开关状态
    pub enabled: bool,

    // 配置
    pub config: serde_json::Value,

    // 审计信息
    pub audit_info: AuditInfo,
}

impl FeatureFlag {
    // ========================================================
    // 工厂方法
    // ========================================================

    /// 创建新特性开关
    pub fn new(
        tenant_id: TenantId,
        feature_key: String,
        enabled: bool,
    ) -> Result<Self, FeatureFlagError> {
        if feature_key.is_empty() {
            return Err(FeatureFlagError::Validation("Feature key cannot be empty".to_string()));
        }

        let id = FeatureFlagId::new();

        Ok(Self {
            id,
            tenant_id,
            feature_key,
            enabled,
            config: serde_json::json!({}),
            audit_info: AuditInfo::default(),
        })
    }

    /// 创建带配置的特性开关
    pub fn new_with_config(
        tenant_id: TenantId,
        feature_key: String,
        enabled: bool,
        config: serde_json::Value,
    ) -> Result<Self, FeatureFlagError> {
        if feature_key.is_empty() {
            return Err(FeatureFlagError::Validation("Feature key cannot be empty".to_string()));
        }

        let id = FeatureFlagId::new();

        Ok(Self {
            id,
            tenant_id,
            feature_key,
            enabled,
            config,
            audit_info: AuditInfo::default(),
        })
    }

    // ========================================================
    // 业务方法
    // ========================================================

    /// 启用特性
    pub fn enable(&mut self) -> Result<FeatureFlagEvent, FeatureFlagError> {
        if self.enabled {
            return Err(FeatureFlagError::AlreadyEnabled);
        }

        self.enabled = true;

        Ok(FeatureFlagEvent::Enabled {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            feature_key: self.feature_key.clone(),
        })
    }

    /// 禁用特性
    pub fn disable(&mut self) -> Result<FeatureFlagEvent, FeatureFlagError> {
        if !self.enabled {
            return Err(FeatureFlagError::AlreadyDisabled);
        }

        self.enabled = false;

        Ok(FeatureFlagEvent::Disabled {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            feature_key: self.feature_key.clone(),
        })
    }

    /// 更新配置
    pub fn update_config(&mut self, config: serde_json::Value) -> Result<FeatureFlagEvent, FeatureFlagError> {
        self.config = config.clone();

        Ok(FeatureFlagEvent::ConfigUpdated {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            feature_key: self.feature_key.clone(),
            config,
        })
    }

    /// 切换状态
    pub fn toggle(&mut self) -> Result<FeatureFlagEvent, FeatureFlagError> {
        self.enabled = !self.enabled;

        if self.enabled {
            Ok(FeatureFlagEvent::Enabled {
                id: self.id.to_string(),
                tenant_id: self.tenant_id.to_string(),
                feature_key: self.feature_key.clone(),
            })
        } else {
            Ok(FeatureFlagEvent::Disabled {
                id: self.id.to_string(),
                tenant_id: self.tenant_id.to_string(),
                feature_key: self.feature_key.clone(),
            })
        }
    }

    // ========================================================
    // 状态检查
    // ========================================================

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn get_config_value<T>(&self, key: &str) -> Option<T>
    where
        T: serde::de::DeserializeOwned,
    {
        self.config.get(key).and_then(|v| serde_json::from_value(v.clone()).ok())
    }
}

// ============================================================
// Entity Trait 实现
// ============================================================

impl Entity for FeatureFlag {
    type Id = FeatureFlagId;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}

impl AggregateRoot for FeatureFlag {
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
pub struct FeatureFlagId(pub Uuid);

impl FeatureFlagId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl Default for FeatureFlagId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for FeatureFlagId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ============================================================
// 错误类型
// ============================================================

#[derive(Debug, thiserror::Error)]
pub enum FeatureFlagError {
    #[error("Feature already enabled")]
    AlreadyEnabled,

    #[error("Feature already disabled")]
    AlreadyDisabled,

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
    fn test_create_feature_flag() {
        let result = FeatureFlag::new(
            TenantId::new(),
            "advanced_analytics".to_string(),
            false,
        );

        assert!(result.is_ok());
        let flag = result.unwrap();
        assert!(!flag.is_enabled());
    }

    #[test]
    fn test_enable_feature() {
        let mut flag = FeatureFlag::new(
            TenantId::new(),
            "advanced_analytics".to_string(),
            false,
        )
        .unwrap();

        assert!(flag.enable().is_ok());
        assert!(flag.is_enabled());
    }

    #[test]
    fn test_disable_feature() {
        let mut flag = FeatureFlag::new(
            TenantId::new(),
            "advanced_analytics".to_string(),
            true,
        )
        .unwrap();

        assert!(flag.disable().is_ok());
        assert!(!flag.is_enabled());
    }

    #[test]
    fn test_toggle_feature() {
        let mut flag = FeatureFlag::new(
            TenantId::new(),
            "advanced_analytics".to_string(),
            false,
        )
        .unwrap();

        assert!(flag.toggle().is_ok());
        assert!(flag.is_enabled());

        assert!(flag.toggle().is_ok());
        assert!(!flag.is_enabled());
    }

    #[test]
    fn test_update_config() {
        let mut flag = FeatureFlag::new(
            TenantId::new(),
            "advanced_analytics".to_string(),
            true,
        )
        .unwrap();

        let config = serde_json::json!({
            "max_reports": 10,
            "retention_days": 90
        });

        assert!(flag.update_config(config).is_ok());
        assert_eq!(flag.get_config_value::<i32>("max_reports"), Some(10));
    }

    #[test]
    fn test_new_with_config() {
        let config = serde_json::json!({"max_items": 50, "enabled_regions": ["us", "eu"]});
        let result = FeatureFlag::new_with_config(
            TenantId::new(),
            "beta_export".to_string(),
            true,
            config.clone(),
        );

        assert!(result.is_ok());
        let flag = result.unwrap();
        assert!(flag.is_enabled());
        assert_eq!(flag.config, config);
        assert_eq!(flag.get_config_value::<i32>("max_items"), Some(50));
    }

    #[test]
    fn test_new_with_config_empty_key_fails() {
        let result = FeatureFlag::new_with_config(
            TenantId::new(),
            "".to_string(),
            true,
            serde_json::json!({}),
        );
        assert!(result.is_err());
    }
}
