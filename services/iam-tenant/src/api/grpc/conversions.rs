use chrono::{DateTime, Utc};

use super::cuba::iam::tenant::AuditInfo;

pub(crate) fn to_timestamp(dt: DateTime<Utc>) -> prost_types::Timestamp {
    prost_types::Timestamp {
        seconds: dt.timestamp(),
        nanos: dt.timestamp_subsec_nanos() as i32,
    }
}

pub(crate) fn to_timestamp_opt(dt: Option<DateTime<Utc>>) -> Option<prost_types::Timestamp> {
    dt.map(to_timestamp)
}

pub(crate) fn to_audit_info(
    created_at: DateTime<Utc>,
    created_by: Option<String>,
    updated_at: DateTime<Utc>,
    updated_by: Option<String>,
) -> AuditInfo {
    AuditInfo {
        created_at: Some(to_timestamp(created_at)),
        created_by: created_by.unwrap_or_default(),
        updated_at: Some(to_timestamp(updated_at)),
        updated_by: updated_by.unwrap_or_default(),
    }
}
