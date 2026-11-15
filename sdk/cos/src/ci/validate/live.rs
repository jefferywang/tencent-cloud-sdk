//! CI 请求校验

use crate::{CosResult, Validate, ci::CreateLiveAuditingJobRequest, ensure_one_of};

use super::helpers::*;

impl Validate for CreateLiveAuditingJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_one_of(&self.r#type, &["live_video"], "Type")?;
        validate_live_input(&self.input)?;
        validate_live_conf(&self.conf)?;
        Ok(())
    }
}
