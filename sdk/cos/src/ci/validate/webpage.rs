//! CI 请求校验

use crate::{CosResult, Validate, ci::CreateWebpageAuditingJobRequest};

use super::helpers::*;

impl Validate for CreateWebpageAuditingJobRequest {
    fn validate(&self) -> CosResult<()> {
        validate_webpage_input(&self.input)?;
        if let Some(conf) = &self.conf {
            validate_webpage_conf(conf)?;
        }
        Ok(())
    }
}
