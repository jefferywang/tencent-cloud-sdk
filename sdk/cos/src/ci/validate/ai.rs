//! AI 内容识别请求校验（同步 + 异步）

use crate::{
    CosError, CosResult, Validate,
    ci::{
        AddSearchImageRequest, AiAnalysisRequest, AiFaceBeautyOptions, AiImageCropOptions,
        AiImageRepairOptions, AiLicenseRecOptions, CreateImageLicenseRecJobRequest,
        CreateImageOcrJobRequest, CreateImageOcrTemplateRequest, CreateImageSearchBucketRequest,
        CreateSegmentVideoBodyJobRequest, CreateVideoTargetRecJobRequest,
        CreateVideoTargetRecTemplateRequest, DeleteSearchImageRequest, FaceEffectOptions,
        GenerateQrcodeOptions, ImageTargetRecOptions, SearchImageOptions, UpdateAiQueueRequest,
    },
    ensure_non_empty_str,
};

impl Validate for CreateImageSearchBucketRequest {
    fn validate(&self) -> CosResult<()> {
        if self.max_capacity <= 0 {
            return Err(CosError::InvalidParameter(
                "MaxCapacity must be positive".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for DeleteSearchImageRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.entity_id, "EntityId")?;
        Ok(())
    }
}

impl Validate for AddSearchImageRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.entity_id, "EntityId")?;
        if self.entity_id.chars().count() > 64 {
            return Err(CosError::InvalidParameter(
                "EntityId must be at most 64 characters".into(),
            ));
        }
        if self
            .custom_content
            .as_ref()
            .is_some_and(|s| s.chars().count() > 4096)
        {
            return Err(CosError::InvalidParameter(
                "CustomContent must be at most 4096 characters".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for SearchImageOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(limit) = self.limit
            && !(1..=100).contains(&limit)
        {
            return Err(CosError::InvalidParameter(
                "Limit must be in [1, 100]".into(),
            ));
        }
        if let Some(offset) = self.offset
            && offset < 0
        {
            return Err(CosError::InvalidParameter("Offset must be >= 0".into()));
        }
        Ok(())
    }
}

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

impl Validate for AiFaceBeautyOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(strength) = self.strength
            && !(0.0..=1.0).contains(&strength)
        {
            return Err(CosError::InvalidParameter(
                "strength must be in [0, 1]".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for ImageTargetRecOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.fileid, "fileid")?;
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
