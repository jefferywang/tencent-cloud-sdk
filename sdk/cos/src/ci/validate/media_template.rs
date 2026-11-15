//! 媒体处理模板请求校验

use crate::{
    CosResult, Validate,
    ci::{
        CreateMediaAnimationTemplateRequest, CreateMediaConcatTemplateRequest,
        CreateMediaSmartCoverTemplateRequest, CreateMediaSnapshotTemplateRequest,
        CreateMediaTranscodeTemplateRequest, CreateMediaVideoEnhanceTemplateRequest,
        CreateMediaVideoMontageTemplateRequest, CreateMediaWatermarkTemplateRequest,
    },
    ensure_non_empty_str,
};

impl Validate for CreateMediaTranscodeTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.container.format, "Container.Format")?;
        Ok(())
    }
}

impl Validate for CreateMediaConcatTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.concat_template.container.format, "Container.Format")?;
        Ok(())
    }
}

impl Validate for CreateMediaVideoMontageTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.container.format, "Container.Format")?;
        Ok(())
    }
}

impl Validate for CreateMediaSnapshotTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.snapshot.mode, "Snapshot.Mode")?;
        Ok(())
    }
}

impl Validate for CreateMediaVideoEnhanceTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        Ok(())
    }
}

impl Validate for CreateMediaWatermarkTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.watermark.r#type, "Watermark.Type")?;
        Ok(())
    }
}

impl Validate for CreateMediaAnimationTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.container.format, "Container.Format")?;
        Ok(())
    }
}

impl Validate for CreateMediaSmartCoverTemplateRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.name, "Name")?;
        Ok(())
    }
}
