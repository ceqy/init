//! NumberRange 仓储接口

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::number_range::{NumberRange, NumberReservation, NumberRangeStatus};
use crate::error::ServiceResult;

#[async_trait]
pub trait NumberRangeRepository: Send + Sync {
    // ---- CRUD ----

    async fn find_by_id(&self, id: Uuid) -> ServiceResult<Option<NumberRange>>;

    async fn find_by_key(
        &self,
        object_type: &str,
        subobject: &str,
        fiscal_year: &str,
    ) -> ServiceResult<Option<NumberRange>>;

    async fn save(&self, nr: &NumberRange) -> ServiceResult<()>;

    async fn update(&self, nr: &NumberRange) -> ServiceResult<()>;

    async fn delete(&self, id: Uuid) -> ServiceResult<()>;

    async fn list(
        &self,
        object_type: Option<&str>,
        subobject: Option<&str>,
        status: Option<NumberRangeStatus>,
        limit: i64,
        offset: i64,
    ) -> ServiceResult<Vec<NumberRange>>;

    async fn count(
        &self,
        object_type: Option<&str>,
        subobject: Option<&str>,
        status: Option<NumberRangeStatus>,
    ) -> ServiceResult<i64>;

    // ---- 原子取号 ----

    /// 原子递增 current_number 并返回新值。
    /// 实现应使用 SELECT ... FOR UPDATE 保证并发安全。
    async fn get_next_number(&self, id: Uuid) -> ServiceResult<(NumberRange, i64)>;

    /// 批量取号，返回 (更新后的 NumberRange, 分配的编号列表)
    async fn get_next_numbers(
        &self,
        id: Uuid,
        quantity: i32,
    ) -> ServiceResult<(NumberRange, Vec<i64>)>;

    /// 重置 current_number
    async fn reset_current_number(&self, id: Uuid, reset_to: i64) -> ServiceResult<()>;

    // ---- 预留 ----

    async fn save_reservation(&self, reservation: &NumberReservation) -> ServiceResult<()>;

    async fn find_reservation_by_id(&self, id: Uuid) -> ServiceResult<Option<NumberReservation>>;

    async fn release_reservation(&self, id: Uuid) -> ServiceResult<()>;
}
