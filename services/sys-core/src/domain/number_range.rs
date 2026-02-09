//! NumberRange 领域实体

use chrono::{Datelike, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

// ============================================================================
// 值对象 / 枚举
// ============================================================================

/// 编号范围状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i16)]
pub enum NumberRangeStatus {
    Active = 1,
    Inactive = 2,
    Exhausted = 3,
    Warning = 4,
}

impl NumberRangeStatus {
    pub fn from_i16(v: i16) -> Option<Self> {
        match v {
            1 => Some(Self::Active),
            2 => Some(Self::Inactive),
            3 => Some(Self::Exhausted),
            4 => Some(Self::Warning),
            _ => None,
        }
    }

    pub fn as_i16(self) -> i16 {
        self as i16
    }
}

/// 重置频率
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i16)]
pub enum ResetFrequency {
    Never = 1,
    Daily = 2,
    Monthly = 3,
    Yearly = 4,
    FiscalYear = 5,
}

impl ResetFrequency {
    pub fn from_i16(v: i16) -> Option<Self> {
        match v {
            1 => Some(Self::Never),
            2 => Some(Self::Daily),
            3 => Some(Self::Monthly),
            4 => Some(Self::Yearly),
            5 => Some(Self::FiscalYear),
            _ => None,
        }
    }

    pub fn as_i16(self) -> i16 {
        self as i16
    }
}

/// 预留状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i16)]
pub enum ReservationStatus {
    Active = 1,
    Used = 2,
    Expired = 3,
    Released = 4,
}

impl ReservationStatus {
    pub fn from_i16(v: i16) -> Option<Self> {
        match v {
            1 => Some(Self::Active),
            2 => Some(Self::Used),
            3 => Some(Self::Expired),
            4 => Some(Self::Released),
            _ => None,
        }
    }

    pub fn as_i16(self) -> i16 {
        self as i16
    }
}

/// 模式段类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum SegmentType {
    Fixed = 1,
    Number = 2,
    Year = 3,
    Month = 4,
    Day = 5,
    CompanyCode = 6,
    Plant = 7,
    Custom = 8,
}

impl SegmentType {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            1 => Some(Self::Fixed),
            2 => Some(Self::Number),
            3 => Some(Self::Year),
            4 => Some(Self::Month),
            5 => Some(Self::Day),
            6 => Some(Self::CompanyCode),
            7 => Some(Self::Plant),
            8 => Some(Self::Custom),
            _ => None,
        }
    }
}

// ============================================================================
// 编号模式
// ============================================================================

/// 模式段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternSegment {
    pub segment_type: SegmentType,
    pub value: String,
    pub length: i32,
    pub format: String,
}

/// 编号模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumberingPattern {
    pub template: String,
    pub segments: Vec<PatternSegment>,
}

// ============================================================================
// 核心实体
// ============================================================================

/// 编号范围
#[derive(Debug, Clone)]
pub struct NumberRange {
    pub id: Uuid,
    pub object_type: String,
    pub subobject: String,
    pub fiscal_year: String,

    // 编号规则
    pub prefix: String,
    pub suffix: String,
    pub number_length: i32,
    pub from_number: i64,
    pub to_number: i64,
    pub current_number: i64,
    pub external_numbering: bool,

    // 高级选项
    pub pattern: Option<NumberingPattern>,
    pub year_dependent: bool,
    pub month_dependent: bool,
    pub auto_reset: bool,
    pub reset_frequency: ResetFrequency,

    // 状态
    pub status: NumberRangeStatus,
    pub warning_threshold: i64,
    pub last_used_at: Option<NaiveDateTime>,

    // 审计
    pub created_by: String,
    pub created_at: NaiveDateTime,
    pub updated_by: String,
    pub updated_at: NaiveDateTime,
}

impl NumberRange {
    /// 格式化编号
    ///
    /// 如果有 pattern，按 segments 拼接；否则用 prefix + 零填充数字 + suffix。
    pub fn format_number(&self, raw_number: i64, context: &HashMap<String, String>) -> String {
        if let Some(ref pat) = self.pattern {
            if !pat.segments.is_empty() {
                return self.format_with_segments(&pat.segments, raw_number, context);
            }
        }
        // 默认格式: PREFIX + 零填充 + SUFFIX
        let num_str = format!("{:0>width$}", raw_number, width = self.number_length as usize);
        format!("{}{}{}", self.prefix, num_str, self.suffix)
    }

    fn format_with_segments(
        &self,
        segments: &[PatternSegment],
        raw_number: i64,
        context: &HashMap<String, String>,
    ) -> String {
        let now = Utc::now();
        let mut result = String::new();
        for seg in segments {
            match seg.segment_type {
                SegmentType::Fixed => result.push_str(&seg.value),
                SegmentType::Number => {
                    let width = if seg.length > 0 {
                        seg.length as usize
                    } else {
                        self.number_length as usize
                    };
                    result.push_str(&format!("{:0>width$}", raw_number, width = width));
                }
                SegmentType::Year => {
                    result.push_str(&format!("{:04}", now.year()));
                }
                SegmentType::Month => {
                    result.push_str(&format!("{:02}", now.month()));
                }
                SegmentType::Day => {
                    result.push_str(&format!("{:02}", now.day()));
                }
                SegmentType::CompanyCode => {
                    result.push_str(context.get("company_code").map(|s| s.as_str()).unwrap_or(""));
                }
                SegmentType::Plant => {
                    result.push_str(context.get("plant").map(|s| s.as_str()).unwrap_or(""));
                }
                SegmentType::Custom => {
                    let key = &seg.value;
                    result.push_str(context.get(key).map(|s| s.as_str()).unwrap_or(""));
                }
            }
        }
        result
    }

    /// 剩余可用编号数
    pub fn remaining(&self) -> i64 {
        self.to_number - self.current_number
    }

    /// 是否已用尽
    pub fn is_exhausted(&self) -> bool {
        self.current_number >= self.to_number
    }

    /// 是否处于预警状态
    pub fn is_warning(&self) -> bool {
        self.remaining() <= self.warning_threshold && !self.is_exhausted()
    }

    /// 使用率百分比
    pub fn usage_percentage(&self) -> f64 {
        let total = self.to_number - self.from_number;
        if total <= 0 {
            return 100.0;
        }
        let used = self.current_number - self.from_number;
        (used as f64 / total as f64) * 100.0
    }
}

/// 编号预留
#[derive(Debug, Clone)]
pub struct NumberReservation {
    pub id: Uuid,
    pub number_range_id: Uuid,
    pub number: String,
    pub reserved_by: String,
    pub reserved_at: NaiveDateTime,
    pub expires_at: NaiveDateTime,
    pub status: ReservationStatus,
}

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn make_range() -> NumberRange {
        NumberRange {
            id: Uuid::new_v4(),
            object_type: "SALES_ORDER".into(),
            subobject: String::new(),
            fiscal_year: String::new(),
            prefix: "SO-".into(),
            suffix: String::new(),
            number_length: 5,
            from_number: 1,
            to_number: 99999,
            current_number: 42,
            external_numbering: false,
            pattern: None,
            year_dependent: false,
            month_dependent: false,
            auto_reset: false,
            reset_frequency: ResetFrequency::Never,
            status: NumberRangeStatus::Active,
            warning_threshold: 100,
            last_used_at: None,
            created_by: String::new(),
            created_at: Utc::now().naive_utc(),
            updated_by: String::new(),
            updated_at: Utc::now().naive_utc(),
        }
    }

    #[test]
    fn format_number_default() {
        let nr = make_range();
        let ctx = HashMap::new();
        assert_eq!(nr.format_number(1, &ctx), "SO-00001");
        assert_eq!(nr.format_number(12345, &ctx), "SO-12345");
    }

    #[test]
    fn format_number_with_segments() {
        let mut nr = make_range();
        nr.pattern = Some(NumberingPattern {
            template: "{PREFIX}{YYYY}{MM}{NUMBER}".into(),
            segments: vec![
                PatternSegment {
                    segment_type: SegmentType::Fixed,
                    value: "SO-".into(),
                    length: 0,
                    format: String::new(),
                },
                PatternSegment {
                    segment_type: SegmentType::Year,
                    value: String::new(),
                    length: 4,
                    format: String::new(),
                },
                PatternSegment {
                    segment_type: SegmentType::Month,
                    value: String::new(),
                    length: 2,
                    format: String::new(),
                },
                PatternSegment {
                    segment_type: SegmentType::Fixed,
                    value: "-".into(),
                    length: 0,
                    format: String::new(),
                },
                PatternSegment {
                    segment_type: SegmentType::Number,
                    value: String::new(),
                    length: 5,
                    format: String::new(),
                },
            ],
        });
        let ctx = HashMap::new();
        let result = nr.format_number(1, &ctx);
        let now = Utc::now();
        let expected = format!("SO-{}{:02}-00001", now.year(), now.month());
        assert_eq!(result, expected);
    }

    #[test]
    fn remaining_and_exhausted() {
        let mut nr = make_range();
        assert_eq!(nr.remaining(), 99999 - 42);
        assert!(!nr.is_exhausted());

        nr.current_number = 99999;
        assert_eq!(nr.remaining(), 0);
        assert!(nr.is_exhausted());
    }

    #[test]
    fn warning_threshold() {
        let mut nr = make_range();
        nr.current_number = 99899;
        nr.warning_threshold = 100;
        assert!(nr.is_warning());

        nr.current_number = 99999;
        assert!(!nr.is_warning()); // exhausted, not warning
    }

    #[test]
    fn usage_percentage() {
        let mut nr = make_range();
        nr.from_number = 1;
        nr.to_number = 100;
        nr.current_number = 51;
        assert!((nr.usage_percentage() - 50.505).abs() < 0.01);
    }
}
