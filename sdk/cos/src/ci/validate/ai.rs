//! AI 内容识别异步任务请求校验

use crate::{
    CosError, CosResult, Validate,
    ci::{
        CreateImageLicenseRecJobRequest, CreateImageOcrJobRequest, CreateImageOcrTemplateRequest,
        CreateSegmentVideoBodyJobRequest, CreateVideoTargetRecJobRequest,
        CreateVideoTargetRecTemplateRequest, UpdateAiQueueRequest,
    },
    ensure_non_empty_str,
};

impl Validate for UpdateAiQueueRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.state, "State")?;
        Ok(())
    }
}

impl Validate for CreateImageOcrTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        Ok(())
    }
}

impl Validate for CreateImageOcrJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self.operation.image_ocr.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.ImageOCR is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for CreateImageLicenseRecJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &self.operation.image_license_rec.card_type,
            "ImageLicenseRec.CardType",
        )?;
        Ok(())
    }
}

impl Validate for CreateVideoTargetRecTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        Ok(())
    }
}

impl Validate for CreateVideoTargetRecJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self
            .operation
            .template_id
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self.operation.video_target_rec.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Operation.TemplateId or Operation.VideoTargetRec is required".into(),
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

impl Validate for CreateSegmentVideoBodyJobRequest {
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
