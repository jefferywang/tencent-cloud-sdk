//! Batch 请求体 / 选项的 [`Validate`] 实现

use crate::{
    CosResult, Validate,
    batch::{CreateJobRequest, ListJobsOptions},
    ensure_in_range, ensure_str_len,
};

impl Validate for CreateJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_in_range(&self.priority, 0..=i32::MAX, "priority")?;
        ensure_str_len(&self.client_request_token, 1..=64, "client_request_token")?;
        Ok(())
    }
}

impl Validate for ListJobsOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(max) = self.max_results {
            ensure_in_range(&max, 1..=1000, "max_results")?;
        }
        Ok(())
    }
}
