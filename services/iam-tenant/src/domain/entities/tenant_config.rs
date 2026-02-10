// services/iam-tenant/src/domain/entities/tenant_config.rs

use common::AuditInfo;
use domain_core::{AggregateRoot, Entity};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::TenantId;
use crate::domain::events::TenantConfigEvent;

// ============================================================
// 聚合根定义
// ============================================================

/// 租户配置聚合根 - 管理租户个性化设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantConfig {
    // 标识
    pub id: TenantConfigId,
    pub tenant_id: TenantId,
    pub config_type: ConfigType,

    // 配置内容
    pub config_data: serde_json::Value,

    // 审计信息
    pub audit_info: AuditInfo,
}

impl TenantConfig {
    // ========================================================
    // 工厂方法
    // ========================================================

    /// 创建新配置
    pub fn new(
        tenant_id: TenantId,
        config_type: ConfigType,
        config_data: serde_json::Value,
    ) -> Result<Self, TenantConfigError> {
        // 验证配置数据
        Self::validate_config(&config_type, &config_data)?;

        let id = TenantConfigId::new();

        Ok(Self {
            id,
            tenant_id,
            config_type,
            config_data,
            audit_info: AuditInfo::default(),
        })
    }

    // ========================================================
    // 业务方法
    // ========================================================

    /// 更新配置
    pub fn update(&mut self, config_data: serde_json::Value) -> Result<TenantConfigEvent, TenantConfigError> {
        // 验证配置数据
        Self::validate_config(&self.config_type, &config_data)?;

        self.config_data = config_data.clone();

        Ok(TenantConfigEvent::Updated {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            config_type: self.config_type.to_string(),
            config_data,
        })
    }

    /// 合并配置
    pub fn merge(&mut self, partial_config: serde_json::Value) -> Result<TenantConfigEvent, TenantConfigError> {
        if let serde_json::Value::Object(ref mut current) = self.config_data
            && let serde_json::Value::Object(partial) = partial_config
        {
            for (key, value) in partial {
                current.insert(key, value);
            }
        }

        Ok(TenantConfigEvent::Updated {
            id: self.id.to_string(),
            tenant_id: self.tenant_id.to_string(),
            config_type: self.config_type.to_string(),
            config_data: self.config_data.clone(),
        })
    }

    /// 删除配置键
    pub fn remove_key(&mut self, key: &str) -> Result<(), TenantConfigError> {
        if let serde_json::Value::Object(ref mut obj) = self.config_data {
            obj.remove(key);
        }
        Ok(())
    }

    // ========================================================
    // 验证方法
    // ========================================================

    fn validate_config(config_type: &ConfigType, config_data: &serde_json::Value) -> Result<(), TenantConfigError> {
        match config_type {
            ConfigType::Branding => Self::validate_branding(config_data),
            ConfigType::Security => Self::validate_security(config_data),
            ConfigType::Identity => Self::validate_identity(config_data),
            ConfigType::Features => Self::validate_features(config_data),
        }
    }

    fn validate_branding(config: &serde_json::Value) -> Result<(), TenantConfigError> {
        // 验证品牌配置
        if let Some(logo_url) = config.get("logo_url")
            && !logo_url.is_string()
        {
            return Err(TenantConfigError::Validation("logo_url must be a string".to_string()));
        }

        if let Some(primary_color) = config.get("primary_color")
            && !primary_color.is_string()
        {
            return Err(TenantConfigError::Validation("primary_color must be a string".to_string()));
        }

        Ok(())
    }

    fn validate_security(config: &serde_json::Value) -> Result<(), TenantConfigError> {
        // 验证安全配置
        if let Some(mfa_required) = config.get("mfa_required")
            && !mfa_required.is_boolean()
        {
            return Err(TenantConfigError::Validation("mfa_required must be a boolean".to_string()));
        }

        Ok(())
    }

    fn validate_identity(config: &serde_json::Value) -> Result<(), TenantConfigError> {
        // 验证身份配置
        if let Some(idp_type) = config.get("idp_type") {
            if !idp_type.is_string() {
                return Err(TenantConfigError::Validation("idp_type must be a string".to_string()));
            }

            let valid_types = ["okta", "azure_ad", "ldap", "saml"];
            if let Some(type_str) = idp_type.as_str()
                && !valid_types.contains(&type_str)
            {
                return Err(TenantConfigError::Validation(format!("Invalid idp_type: {}", type_str)));
            }
        }

        Ok(())
    }

    fn validate_features(_config: &serde_json::Value) -> Result<(), TenantConfigError> {
        // 特性配置验证
        Ok(())
    }

    // ========================================================
    // 状态检查
    // ========================================================

    pub fn get_value<T>(&self, key: &str) -> Option<T>
    where
        T: serde::de::DeserializeOwned,
    {
        self.config_data.get(key).and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    pub fn has_key(&self, key: &str) -> bool {
        self.config_data.get(key).is_some()
    }
}

// ============================================================
// Entity Trait 实现
// ============================================================

impl Entity for TenantConfig {
    type Id = TenantConfigId;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}

impl AggregateRoot for TenantConfig {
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
pub struct TenantConfigId(pub Uuid);

impl TenantConfigId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl Default for TenantConfigId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TenantConfigId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ============================================================
// 配置类型枚举
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConfigType {
    Branding,  // 品牌配置
    Security,  // 安全配置
    Identity,  // 身份配置
    Features,  // 特性配置
}

impl std::fmt::Display for ConfigType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Branding => write!(f, "branding"),
            Self::Security => write!(f, "security"),
            Self::Identity => write!(f, "identity"),
            Self::Features => write!(f, "features"),
        }
    }
}

impl std::str::FromStr for ConfigType {
    type Err = TenantConfigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "branding" => Ok(Self::Branding),
            "security" => Ok(Self::Security),
            "identity" => Ok(Self::Identity),
            "features" => Ok(Self::Features),
            _ => Err(TenantConfigError::Validation(format!("Invalid config type: {}", s))),
        }
    }
}

// sqlx Type 实现 - 存储为字符串
impl sqlx::Type<sqlx::Postgres> for ConfigType {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <String as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Postgres> for ConfigType {
    fn encode_by_ref(&self, buf: &mut sqlx::postgres::PgArgumentBuffer) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Send + Sync>> {
        <String as sqlx::Encode<sqlx::Postgres>>::encode_by_ref(&self.to_string(), buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for ConfigType {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <String as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        s.parse().map_err(|e: TenantConfigError| e.boxed())
    }
}

// ============================================================
// 错误类型
// ============================================================

#[derive(Debug, thiserror::Error)]
pub enum TenantConfigError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Business rule violation: {0}")]
    BusinessRule(String),
}

// 实现 std::error::Error (thiserror 已经实现了，但需要确保可以转换为 BoxDynError)
impl TenantConfigError {
    pub fn boxed(self) -> Box<dyn std::error::Error + Send + Sync> {
        Box::new(self)
    }
}

// ============================================================
// 单元测试
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_branding_config() {
        let config_data = serde_json::json!({
            "logo_url": "https://example.com/logo.png",
            "primary_color": "#123456"
        });

        let result = TenantConfig::new(
            TenantId::new(),
            ConfigType::Branding,
            config_data,
        );

        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.config_type, ConfigType::Branding);
    }

    #[test]
    fn test_update_config() {
        let mut config = TenantConfig::new(
            TenantId::new(),
            ConfigType::Security,
            serde_json::json!({
                "mfa_required": false
            }),
        )
        .unwrap();

        let new_data = serde_json::json!({
            "mfa_required": true
        });

        assert!(config.update(new_data).is_ok());
        assert_eq!(config.get_value::<bool>("mfa_required"), Some(true));
    }

    #[test]
    fn test_merge_config() {
        let mut config = TenantConfig::new(
            TenantId::new(),
            ConfigType::Branding,
            serde_json::json!({
                "logo_url": "https://example.com/logo.png"
            }),
        )
        .unwrap();

        let partial = serde_json::json!({
            "primary_color": "#123456"
        });

        assert!(config.merge(partial).is_ok());
        assert!(config.has_key("logo_url"));
        assert!(config.has_key("primary_color"));
    }

    #[test]
    fn test_remove_key() {
        let mut config = TenantConfig::new(
            TenantId::new(),
            ConfigType::Branding,
            serde_json::json!({
                "logo_url": "https://example.com/logo.png",
                "primary_color": "#123456"
            }),
        )
        .unwrap();

        assert!(config.has_key("logo_url"));
        config.remove_key("logo_url").unwrap();
        assert!(!config.has_key("logo_url"));
        // Other keys remain
        assert!(config.has_key("primary_color"));
    }

    #[test]
    fn test_remove_nonexistent_key() {
        let mut config = TenantConfig::new(
            TenantId::new(),
            ConfigType::Branding,
            serde_json::json!({"logo_url": "https://example.com/logo.png"}),
        )
        .unwrap();

        // Removing a key that doesn't exist should not error
        assert!(config.remove_key("nonexistent").is_ok());
    }

    #[test]
    fn test_validate_identity_config() {
        let valid_config = serde_json::json!({
            "idp_type": "okta",
            "client_id": "abc123"
        });

        let result = TenantConfig::new(
            TenantId::new(),
            ConfigType::Identity,
            valid_config,
        );

        assert!(result.is_ok());

        let invalid_config = serde_json::json!({
            "idp_type": "invalid_provider"
        });

        let result = TenantConfig::new(
            TenantId::new(),
            ConfigType::Identity,
            invalid_config,
        );

        assert!(result.is_err());
    }
}
