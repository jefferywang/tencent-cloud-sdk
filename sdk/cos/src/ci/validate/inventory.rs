//! CI 请求校验

use crate::{
    CosResult, Validate,
    ci::{CreateInventoryTriggerJobRequest, DescribeInventoryTriggerJobsOptions},
    ensure_in_range, ensure_max_str_len, ensure_non_empty_str, ensure_one_of,
};

impl Validate for CreateInventoryTriggerJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_max_str_len(&self.name, 128, "Name")?;
        ensure_one_of(&self.r#type, &["Job", "Workflow"], "Type")?;

        let has_manifest = self.input.manifest.as_ref().is_some_and(|s| !s.is_empty());
        let has_url_file = self.input.url_file.as_ref().is_some_and(|s| !s.is_empty());
        let has_prefix = self.input.prefix.as_ref().is_some_and(|s| !s.is_empty());
        let has_object = self.input.object.as_ref().is_some_and(|s| !s.is_empty());
        if !(has_manifest || has_url_file || has_prefix || has_object) {
            return Err(crate::CosError::InvalidParameter(
                "Input requires at least one of Manifest/UrlFile/Prefix/Object".into(),
            ));
        }

        match self.r#type.as_str() {
            "Job" => {
                let tag = self.operation.tag.as_deref().unwrap_or("");
                ensure_non_empty_str(tag, "Operation.Tag")?;
                let has_template = self
                    .operation
                    .job_param
                    .as_ref()
                    .and_then(|p| p.template_id.as_deref())
                    .is_some_and(|s| !s.is_empty());
                if !has_template {
                    // 允许仅填 JobParam 其它细项，但至少要有 JobParam
                    if self.operation.job_param.is_none() {
                        return Err(crate::CosError::InvalidParameter(
                            "Operation.JobParam is required when Type=Job".into(),
                        ));
                    }
                }
            }
            "Workflow" => {
                let ids = self.operation.workflow_ids.as_deref().unwrap_or("");
                ensure_non_empty_str(ids, "Operation.WorkflowIds")?;
            }
            _ => {}
        }
        Ok(())
    }
}

impl Validate for DescribeInventoryTriggerJobsOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(t) = self.r#type.as_deref() {
            ensure_one_of(t, &["Job", "Workflow"], "type")?;
        }
        if let Some(order) = self.order_by_time.as_deref() {
            ensure_one_of(order, &["Desc", "Asc"], "orderByTime")?;
        }
        if let Some(size) = self.size {
            ensure_in_range(&size, 1..=100, "size")?;
        }
        Ok(())
    }
}
