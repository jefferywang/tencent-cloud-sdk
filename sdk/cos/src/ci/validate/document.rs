//! CI 请求校验

use crate::{CosResult, Validate, ci::CreateDocumentAuditingJobRequest};

use super::helpers::*;

impl Validate for CreateDocumentAuditingJobRequest {
    fn validate(&self) -> CosResult<()> {
        validate_document_input(&self.input)?;
        if let Some(conf) = &self.conf {
            validate_document_conf(conf)?;
        }
        Ok(())
    }
}
