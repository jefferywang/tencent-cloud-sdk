//! 文档处理请求校验

use crate::{
    CosError, CosResult, Validate,
    ci::{
        CreateDocAigcMetadataJobRequest, CreateDocProcessJobRequest, DescribeDocProcessJobsOptions,
        UpdateDocQueueRequest,
    },
    ensure_non_empty_str,
};

impl Validate for UpdateDocQueueRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.state, "State")?;
        Ok(())
    }
}

impl Validate for CreateDocProcessJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for DescribeDocProcessJobsOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "tag")?;
        Ok(())
    }
}

impl Validate for CreateDocAigcMetadataJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &self.operation.doc_aigc_metadata.aigc_metadata.label,
            "AIGCMetadata.Label",
        )?;
        ensure_non_empty_str(
            self.operation.output.region.as_deref().unwrap_or(""),
            "Output.Region",
        )?;
        ensure_non_empty_str(
            self.operation.output.bucket.as_deref().unwrap_or(""),
            "Output.Bucket",
        )?;
        ensure_non_empty_str(
            self.operation.output.object.as_deref().unwrap_or(""),
            "Output.Object",
        )?;
        Ok(())
    }
}
