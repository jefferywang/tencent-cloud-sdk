//! 图片异步处理请求校验

use crate::{
    CosError, CosResult, Validate,
    ci::{CreateImageInspectJobRequest, CreatePicProcessJobRequest},
    ensure_non_empty_str,
};

impl Validate for CreatePicProcessJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self
                .operation
                .pic_process
                .as_ref()
                .is_none_or(|p| p.process_rule.is_empty())
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.PicProcess.ProcessRule is required".into(),
            ));
        }
        if self.operation.output.is_none() {
            return Err(CosError::InvalidParameter(
                "Operation.Output is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for CreateImageInspectJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        Ok(())
    }
}
