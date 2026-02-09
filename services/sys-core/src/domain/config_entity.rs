//! Config 领域实体

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// 枚举
// ============================================================================

/// 配置值类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i16)]
pub enum ConfigValueType {
    String = 1,
    Integer = 2,
    Decimal = 3,
    Boolean = 4,
    Date = 5,
    DateTime = 6,
    Json = 7,
    Enum = 8,
}

impl ConfigValueType {
    pub fn from_i16(v: i16) -> Option<Self> {
        match v {
            1 => Some(Self::String),
            2 => Some(Self::Integer),
            3 => Some(Self::Decimal),
            4 => Some(Self::Boolean),
            5 => Some(Self::Date),
            6 => Some(Self::DateTime),
            7 => Some(Self::Json),
            8 => Some(Self::Enum),
            _ => None,
        }
    }

    pub fn as_i16(self) -> i16 {
        self as i16
    }
}

/// 配置作用域
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i16)]
pub enum ConfigScope {
    Global = 1,
    Company = 2,
    Plant = 3,
    User = 4,
    Role = 5,
}

impl ConfigScope {
    pub fn from_i16(v: i16) -> Option<Self> {
        match v {
            1 => Some(Self::Global),
            2 => Some(Self::Company),
            3 => Some(Self::Plant),
            4 => Some(Self::User),
            5 => Some(Self::Role),
            _ => None,
        }
    }

    pub fn as_i16(self) -> i16 {
        self as i16
    }
}

// ============================================================================
// 多语言文本
// ============================================================================

/// 多语言文本
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalizedText {
    pub default_text: String,
    pub translations: std::collections::HashMap<String, String>,
}

// ============================================================================
// 核心实体
// ============================================================================

/// 配置项
#[derive(Debug, Clone)]
pub struct Config {
    pub id: Uuid,
    pub key: String,
    pub name: String,
    pub localized_name: Option<LocalizedText>,
    pub description: String,

    // 分组
    pub group_id: Option<Uuid>,

    // 值
    pub value_type: ConfigValueType,
    pub value: String,
    pub default_value: String,

    // 约束
    pub is_required: bool,
    pub is_encrypted: bool,
    pub validation_rule: String,
    pub allowed_values: Vec<String>,
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,

    // 作用域
    pub scope: ConfigScope,
    pub scope_value: String,

    // 状态
    pub is_active: bool,
    pub is_readonly: bool,

    // 审计
    pub created_by: String,
    pub created_at: NaiveDateTime,
    pub updated_by: String,
    pub updated_at: NaiveDateTime,
}

/// 配置组
#[derive(Debug, Clone)]
pub struct ConfigGroup {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub localized_name: Option<LocalizedText>,
    pub description: String,
    pub parent_id: Option<Uuid>,
    pub sort_order: i32,

    // 审计
    pub created_by: String,
    pub created_at: NaiveDateTime,
    pub updated_by: String,
    pub updated_at: NaiveDateTime,
}

/// 配置变更记录
#[derive(Debug, Clone)]
pub struct ConfigChangeRecord {
    pub id: Uuid,
    pub config_id: Uuid,
    pub change_type: String,
    pub field_name: String,
    pub old_value: String,
    pub new_value: String,
    pub changed_by: String,
    pub changed_at: NaiveDateTime,
    pub change_reason: String,
}

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn config_value_type_roundtrip() {
        for v in [1i16, 2, 3, 4, 5, 6, 7, 8] {
            let t = ConfigValueType::from_i16(v).unwrap();
            assert_eq!(t.as_i16(), v);
        }
        assert!(ConfigValueType::from_i16(0).is_none());
        assert!(ConfigValueType::from_i16(99).is_none());
    }

    #[test]
    fn config_scope_roundtrip() {
        for v in [1i16, 2, 3, 4, 5] {
            let s = ConfigScope::from_i16(v).unwrap();
            assert_eq!(s.as_i16(), v);
        }
        assert!(ConfigScope::from_i16(0).is_none());
    }

    #[test]
    fn localized_text_default() {
        let lt = LocalizedText::default();
        assert!(lt.default_text.is_empty());
        assert!(lt.translations.is_empty());
    }

    #[test]
    fn config_entity_creation() {
        let config = Config {
            id: Uuid::new_v4(),
            key: "system.timezone".into(),
            name: "System Timezone".into(),
            localized_name: None,
            description: "Default timezone".into(),
            group_id: None,
            value_type: ConfigValueType::String,
            value: "Asia/Shanghai".into(),
            default_value: "UTC".into(),
            is_required: true,
            is_encrypted: false,
            validation_rule: String::new(),
            allowed_values: vec![],
            min_value: None,
            max_value: None,
            scope: ConfigScope::Global,
            scope_value: String::new(),
            is_active: true,
            is_readonly: false,
            created_by: "admin".into(),
            created_at: Utc::now().naive_utc(),
            updated_by: "admin".into(),
            updated_at: Utc::now().naive_utc(),
        };
        assert_eq!(config.key, "system.timezone");
        assert_eq!(config.scope, ConfigScope::Global);
    }
}
