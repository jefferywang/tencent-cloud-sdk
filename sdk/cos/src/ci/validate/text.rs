//! CI 请求校验

use crate::{
    CosResult, Validate,
    ci::{AuditTextRequest, CreateTextAuditingJobRequest, ReportTextAuditingBadCaseRequest},
    ensure_non_empty_str,
};

use super::helpers::*;

impl Validate for AuditTextRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.input.content, "Input.Content")?;
        ensure_opt_max_len(self.input.data_id.as_deref(), 512, "Input.DataId")?;
        if let Some(info) = &self.input.user_info {
            validate_auditing_user_info(info, "Input.UserInfo")?;
        }
        if let Some(conf) = &self.conf {
            validate_text_conf(conf)?;
        }
        Ok(())
    }
}

impl Validate for CreateTextAuditingJobRequest {
    fn validate(&self) -> CosResult<()> {
        validate_text_job_input(&self.input)?;
        if let Some(conf) = &self.conf {
            validate_text_job_conf(conf)?;
        }
        Ok(())
    }
}

impl Validate for ReportTextAuditingBadCaseRequest {
    fn validate(&self) -> CosResult<()> {
        if self.content_type != 1 {
            return Err(crate::CosError::InvalidParameter(
                "ContentType must be 1 for text bad case".into(),
            ));
        }
        let text = self.text.as_deref().unwrap_or("");
        ensure_non_empty_str(text, "Text")?;
        ensure_non_empty_str(&self.label, "Label")?;
        ensure_non_empty_str(&self.suggested_label, "SuggestedLabel")?;
        Ok(())
    }
}
