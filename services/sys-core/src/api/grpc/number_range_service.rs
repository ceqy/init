//! NumberRangeService gRPC 实现

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{Duration, Utc};
use tonic::{Request, Response, Status};
use uuid::Uuid;

use super::proto::nr::{
    number_range_service_server::NumberRangeService,
    CreateNumberRangeRequest, CreateNumberRangeResponse,
    DeleteNumberRangeRequest,
    GetNextNumberRequest, GetNextNumberResponse,
    GetNextNumbersRequest, GetNextNumbersResponse,
    GetNumberRangeRequest, GetNumberRangeResponse,
    GetNumberRangeStatusRequest, GetNumberRangeStatusResponse,
    ListNumberRangesRequest, ListNumberRangesResponse,
    NumberRange as ProtoNumberRange,
    NumberReservation as ProtoNumberReservation,
    NumberRangeKey,
    NumberingPattern as ProtoNumberingPattern,
    PatternSegment as ProtoPatternSegment,
    ReleaseNumberRequest,
    ReserveNumberRequest, ReserveNumberResponse,
    ResetNumberRangeRequest,
    UpdateNumberRangeRequest, UpdateNumberRangeResponse,
};
use super::proto::common;

use crate::domain::number_range::*;
use crate::domain::repositories::NumberRangeRepository;
use crate::error::ServiceError;

/// NumberRangeService gRPC 服务实现
#[derive(Clone)]
pub struct NumberRangeServiceImpl {
    repo: Arc<dyn NumberRangeRepository>,
}

impl NumberRangeServiceImpl {
    pub fn new(repo: Arc<dyn NumberRangeRepository>) -> Self {
        Self { repo }
    }
}

// ============================================================================
// 转换辅助
// ============================================================================

fn to_timestamp(dt: chrono::NaiveDateTime) -> prost_types::Timestamp {
    prost_types::Timestamp {
        seconds: dt.and_utc().timestamp(),
        nanos: dt.and_utc().timestamp_subsec_nanos() as i32,
    }
}

fn to_timestamp_opt(dt: Option<chrono::NaiveDateTime>) -> Option<prost_types::Timestamp> {
    dt.map(to_timestamp)
}

fn from_timestamp(ts: &prost_types::Timestamp) -> chrono::NaiveDateTime {
    chrono::DateTime::from_timestamp(ts.seconds, ts.nanos as u32)
        .unwrap_or_default()
        .naive_utc()
}

fn nr_to_proto(nr: &NumberRange) -> ProtoNumberRange {
    let pattern = nr.pattern.as_ref().map(|p| ProtoNumberingPattern {
        template: p.template.clone(),
        segments: p
            .segments
            .iter()
            .map(|s| ProtoPatternSegment {
                r#type: match s.segment_type {
                    SegmentType::Fixed => 1,
                    SegmentType::Number => 2,
                    SegmentType::Year => 3,
                    SegmentType::Month => 4,
                    SegmentType::Day => 5,
                    SegmentType::CompanyCode => 6,
                    SegmentType::Plant => 7,
                    SegmentType::Custom => 8,
                },
                value: s.value.clone(),
                length: s.length,
                format: s.format.clone(),
            })
            .collect(),
    });

    ProtoNumberRange {
        id: nr.id.to_string(),
        object_type: nr.object_type.clone(),
        subobject: nr.subobject.clone(),
        fiscal_year: nr.fiscal_year.clone(),
        prefix: nr.prefix.clone(),
        suffix: nr.suffix.clone(),
        number_length: nr.number_length,
        from_number: nr.from_number,
        to_number: nr.to_number,
        current_number: nr.current_number,
        external_numbering: nr.external_numbering,
        pattern,
        year_dependent: nr.year_dependent,
        month_dependent: nr.month_dependent,
        auto_reset: nr.auto_reset,
        reset_frequency: nr.reset_frequency.as_i16() as i32,
        status: nr.status.as_i16() as i32,
        warning_threshold: nr.warning_threshold,
        last_used_at: to_timestamp_opt(nr.last_used_at),
        audit_info: Some(common::v1::AuditInfo {
            created_by: nr.created_by.clone(),
            created_at: Some(to_timestamp(nr.created_at)),
            updated_by: nr.updated_by.clone(),
            updated_at: Some(to_timestamp(nr.updated_at)),
        }),
    }
}

fn pattern_from_proto(p: &ProtoNumberingPattern) -> NumberingPattern {
    NumberingPattern {
        template: p.template.clone(),
        segments: p
            .segments
            .iter()
            .map(|s| PatternSegment {
                segment_type: SegmentType::from_i32(s.r#type).unwrap_or(SegmentType::Fixed),
                value: s.value.clone(),
                length: s.length,
                format: s.format.clone(),
            })
            .collect(),
    }
}

// ============================================================================
// gRPC trait 实现
// ============================================================================

#[tonic::async_trait]
impl NumberRangeService for NumberRangeServiceImpl {
    async fn create_number_range(
        &self,
        request: Request<CreateNumberRangeRequest>,
    ) -> Result<Response<CreateNumberRangeResponse>, Status> {
        let req = request.into_inner();

        if req.object_type.is_empty() {
            return Err(Status::invalid_argument("object_type is required"));
        }
        if req.from_number >= req.to_number {
            return Err(Status::invalid_argument("from_number must be less than to_number"));
        }

        let now = Utc::now().naive_utc();
        let pattern = req.pattern.as_ref().map(pattern_from_proto);

        let reset_frequency = ResetFrequency::from_i16(req.reset_frequency as i16)
            .unwrap_or(ResetFrequency::Never);

        let nr = NumberRange {
            id: Uuid::new_v4(),
            object_type: req.object_type,
            subobject: req.subobject,
            fiscal_year: req.fiscal_year,
            prefix: req.prefix,
            suffix: req.suffix,
            number_length: req.number_length,
            from_number: req.from_number,
            to_number: req.to_number,
            current_number: req.from_number,
            external_numbering: req.external_numbering,
            pattern,
            year_dependent: req.year_dependent,
            month_dependent: req.month_dependent,
            auto_reset: req.auto_reset,
            reset_frequency,
            status: NumberRangeStatus::Active,
            warning_threshold: req.warning_threshold,
            last_used_at: None,
            created_by: String::new(),
            created_at: now,
            updated_by: String::new(),
            updated_at: now,
        };

        self.repo.save(&nr).await.map_err(ServiceError::into)?;

        Ok(Response::new(CreateNumberRangeResponse {
            number_range: Some(nr_to_proto(&nr)),
        }))
    }

    async fn get_number_range(
        &self,
        request: Request<GetNumberRangeRequest>,
    ) -> Result<Response<GetNumberRangeResponse>, Status> {
        let req = request.into_inner();

        let nr = match req.identifier {
            Some(super::proto::nr::get_number_range_request::Identifier::Id(id)) => {
                let uuid = Uuid::parse_str(&id)
                    .map_err(|_| Status::invalid_argument("Invalid UUID"))?;
                self.repo.find_by_id(uuid).await.map_err(ServiceError::into)?
            }
            Some(super::proto::nr::get_number_range_request::Identifier::Key(key)) => {
                self.repo
                    .find_by_key(&key.object_type, &key.subobject, &key.fiscal_year)
                    .await
                    .map_err(ServiceError::into)?
            }
            None => return Err(Status::invalid_argument("identifier is required")),
        };

        let nr = nr.ok_or_else(|| Status::not_found("Number range not found"))?;

        Ok(Response::new(GetNumberRangeResponse {
            number_range: Some(nr_to_proto(&nr)),
        }))
    }

    async fn update_number_range(
        &self,
        request: Request<UpdateNumberRangeRequest>,
    ) -> Result<Response<UpdateNumberRangeResponse>, Status> {
        let req = request.into_inner();
        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("Invalid UUID"))?;

        let mut nr = self
            .repo
            .find_by_id(uuid)
            .await
            .map_err(ServiceError::into)?
            .ok_or_else(|| Status::not_found("Number range not found"))?;

        if !req.prefix.is_empty() {
            nr.prefix = req.prefix;
        }
        if !req.suffix.is_empty() {
            nr.suffix = req.suffix;
        }
        if req.to_number > 0 {
            nr.to_number = req.to_number;
        }
        if req.warning_threshold > 0 {
            nr.warning_threshold = req.warning_threshold;
        }
        if req.status != 0 {
            if let Some(s) = NumberRangeStatus::from_i16(req.status as i16) {
                nr.status = s;
            }
        }
        nr.updated_at = Utc::now().naive_utc();

        self.repo.update(&nr).await.map_err(ServiceError::into)?;

        Ok(Response::new(UpdateNumberRangeResponse {
            number_range: Some(nr_to_proto(&nr)),
        }))
    }

    async fn delete_number_range(
        &self,
        request: Request<DeleteNumberRangeRequest>,
    ) -> Result<Response<()>, Status> {
        let req = request.into_inner();
        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("Invalid UUID"))?;

        self.repo.delete(uuid).await.map_err(ServiceError::into)?;

        Ok(Response::new(()))
    }

    async fn list_number_ranges(
        &self,
        request: Request<ListNumberRangesRequest>,
    ) -> Result<Response<ListNumberRangesResponse>, Status> {
        let req = request.into_inner();

        let (limit, offset, page, page_size) = if let Some(ref pag) = req.pagination {
            let ps = pag.page_size.max(1);
            let p = pag.page.max(1);
            (ps as i64, ((p - 1) * ps) as i64, p, ps)
        } else {
            (20, 0, 1, 20)
        };

        let object_type = if req.object_type.is_empty() { None } else { Some(req.object_type.as_str()) };
        let subobject = if req.subobject.is_empty() { None } else { Some(req.subobject.as_str()) };
        let status = if req.status == 0 {
            None
        } else {
            NumberRangeStatus::from_i16(req.status as i16)
        };

        let items = self
            .repo
            .list(object_type, subobject, status, limit, offset)
            .await
            .map_err(ServiceError::into)?;

        let total = self
            .repo
            .count(object_type, subobject, status)
            .await
            .map_err(ServiceError::into)?;

        let total_pages = ((total as f64) / (page_size as f64)).ceil() as i32;

        Ok(Response::new(ListNumberRangesResponse {
            number_ranges: items.iter().map(nr_to_proto).collect(),
            pagination: Some(common::v1::PaginationResponse {
                total: total as i32,
                page,
                page_size,
                total_pages,
            }),
        }))
    }

    async fn get_next_number(
        &self,
        request: Request<GetNextNumberRequest>,
    ) -> Result<Response<GetNextNumberResponse>, Status> {
        let req = request.into_inner();

        if req.object_type.is_empty() {
            return Err(Status::invalid_argument("object_type is required"));
        }

        // 先按 key 查找
        let nr = self
            .repo
            .find_by_key(&req.object_type, &req.subobject, &req.fiscal_year)
            .await
            .map_err(ServiceError::into)?
            .ok_or_else(|| Status::not_found("Number range not found"))?;

        let (updated_nr, raw_number) = self
            .repo
            .get_next_number(nr.id)
            .await
            .map_err(ServiceError::into)?;

        let formatted = updated_nr.format_number(raw_number, &req.context);

        Ok(Response::new(GetNextNumberResponse {
            number: formatted,
            number_range_id: updated_nr.id.to_string(),
            remaining_numbers: updated_nr.remaining(),
        }))
    }

    async fn get_next_numbers(
        &self,
        request: Request<GetNextNumbersRequest>,
    ) -> Result<Response<GetNextNumbersResponse>, Status> {
        let req = request.into_inner();

        if req.object_type.is_empty() {
            return Err(Status::invalid_argument("object_type is required"));
        }
        if req.quantity <= 0 {
            return Err(Status::invalid_argument("quantity must be > 0"));
        }

        let nr = self
            .repo
            .find_by_key(&req.object_type, &req.subobject, &req.fiscal_year)
            .await
            .map_err(ServiceError::into)?
            .ok_or_else(|| Status::not_found("Number range not found"))?;

        let (updated_nr, raw_numbers) = self
            .repo
            .get_next_numbers(nr.id, req.quantity)
            .await
            .map_err(ServiceError::into)?;

        let formatted: Vec<String> = raw_numbers
            .iter()
            .map(|n| updated_nr.format_number(*n, &req.context))
            .collect();

        Ok(Response::new(GetNextNumbersResponse {
            numbers: formatted,
            number_range_id: updated_nr.id.to_string(),
            remaining_numbers: updated_nr.remaining(),
        }))
    }

    async fn reserve_number(
        &self,
        request: Request<ReserveNumberRequest>,
    ) -> Result<Response<ReserveNumberResponse>, Status> {
        let req = request.into_inner();

        if req.object_type.is_empty() {
            return Err(Status::invalid_argument("object_type is required"));
        }

        let nr = self
            .repo
            .find_by_key(&req.object_type, &req.subobject, &req.fiscal_year)
            .await
            .map_err(ServiceError::into)?
            .ok_or_else(|| Status::not_found("Number range not found"))?;

        // 取一个号
        let (updated_nr, raw_number) = self
            .repo
            .get_next_number(nr.id)
            .await
            .map_err(ServiceError::into)?;

        let formatted = updated_nr.format_number(raw_number, &req.context);
        let now = Utc::now().naive_utc();
        let duration_minutes = if req.duration_minutes > 0 {
            req.duration_minutes
        } else {
            30
        };
        let expires_at = now + Duration::minutes(duration_minutes as i64);

        let reservation = NumberReservation {
            id: Uuid::new_v4(),
            number_range_id: updated_nr.id,
            number: formatted.clone(),
            reserved_by: String::new(),
            reserved_at: now,
            expires_at,
            status: ReservationStatus::Active,
        };

        self.repo
            .save_reservation(&reservation)
            .await
            .map_err(ServiceError::into)?;

        Ok(Response::new(ReserveNumberResponse {
            reservation_id: reservation.id.to_string(),
            number: formatted,
            expires_at: Some(to_timestamp(expires_at)),
        }))
    }

    async fn release_number(
        &self,
        request: Request<ReleaseNumberRequest>,
    ) -> Result<Response<()>, Status> {
        let req = request.into_inner();
        let uuid = Uuid::parse_str(&req.reservation_id)
            .map_err(|_| Status::invalid_argument("Invalid reservation UUID"))?;

        self.repo
            .release_reservation(uuid)
            .await
            .map_err(ServiceError::into)?;

        Ok(Response::new(()))
    }

    async fn get_number_range_status(
        &self,
        request: Request<GetNumberRangeStatusRequest>,
    ) -> Result<Response<GetNumberRangeStatusResponse>, Status> {
        let req = request.into_inner();
        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("Invalid UUID"))?;

        let nr = self
            .repo
            .find_by_id(uuid)
            .await
            .map_err(ServiceError::into)?
            .ok_or_else(|| Status::not_found("Number range not found"))?;

        let total = nr.to_number - nr.from_number;
        let used = nr.current_number - nr.from_number;
        let remaining = nr.remaining();

        Ok(Response::new(GetNumberRangeStatusResponse {
            number_range: Some(nr_to_proto(&nr)),
            total_numbers: total,
            used_numbers: used,
            remaining_numbers: remaining,
            usage_percentage: nr.usage_percentage(),
            is_warning: nr.is_warning(),
            is_exhausted: nr.is_exhausted(),
        }))
    }

    async fn reset_number_range(
        &self,
        request: Request<ResetNumberRangeRequest>,
    ) -> Result<Response<()>, Status> {
        let req = request.into_inner();
        let uuid = Uuid::parse_str(&req.id)
            .map_err(|_| Status::invalid_argument("Invalid UUID"))?;

        let nr = self
            .repo
            .find_by_id(uuid)
            .await
            .map_err(ServiceError::into)?
            .ok_or_else(|| Status::not_found("Number range not found"))?;

        let reset_to = if req.reset_to > 0 {
            req.reset_to
        } else {
            nr.from_number
        };

        self.repo
            .reset_current_number(uuid, reset_to)
            .await
            .map_err(ServiceError::into)?;

        Ok(Response::new(()))
    }
}
