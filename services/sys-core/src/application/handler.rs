//! Business logic handler

use std::sync::Arc;
use crate::domain::repositories::{ConfigRepository, NumberRangeRepository};

pub struct ServiceHandler {
    #[allow(dead_code)]
    number_range_repo: Arc<dyn NumberRangeRepository>,
    #[allow(dead_code)]
    config_repo: Arc<dyn ConfigRepository>,
}

impl ServiceHandler {
    pub fn new(
        number_range_repo: Arc<dyn NumberRangeRepository>,
        config_repo: Arc<dyn ConfigRepository>,
    ) -> Self {
        Self {
            number_range_repo,
            config_repo,
        }
    }
}
