//! AI 内容识别请求校验（同步 + 异步）

use crate::{
    CosError, CosResult, Validate,
    ci::{
        AiAnalysisRequest, AiImageCropOptions, AiImageRepairOptions, AiLicenseRecOptions,
        CreateImageLicenseRecJobRequest, CreateImageOcrJobRequest, CreateImageOcrTemplateRequest,
        CreateSegmentVideoBodyJobRequest, CreateVideoTargetRecJobRequest,
        CreateVideoTargetRecTemplateRequest, FaceEffectOptions, GenerateQrcodeOptions,
        UpdateAiQueueRequest,
    },
    ensure_non_empty_str,
};

impl Validate for AiAnalysisRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.conf.r#type, "Conf.Type")?;
        if self.input.message.content.part.is_empty() {
            return Err(CosError::InvalidParameter(
                "Input.Message.Content.Part is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for AiImageCropOptions {
    fn validate(&self) -> CosResult<()> {
        if self.width <= 0 || self.height <= 0 {
            return Err(CosError::InvalidParameter(
                "width and height must be positive".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for AiImageRepairOptions {
    fn validate(&self) -> CosResult<()> {
        let has_mask = self.mask_pic.as_ref().is_some_and(|s| !s.is_empty())
            || self.mask_poly.as_ref().is_some_and(|s| !s.is_empty());
        if !has_mask {
            return Err(CosError::InvalidParameter(
                "MaskPic or MaskPoly is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for GenerateQrcodeOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.qrcode_content, "qrcode-content")?;
        Ok(())
    }
}

impl Validate for FaceEffectOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.r#type, "type")?;
        Ok(())
    }
}

impl Validate for AiLicenseRecOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.card_type, "CardType")?;
        Ok(())
    }
}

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
