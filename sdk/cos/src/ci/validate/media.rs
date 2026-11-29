//! 媒体处理异步任务请求校验

use crate::{
    CosError, CosResult, Validate,
    ci::{
        CreateGeneratePlayListJobRequest, CreateMediaAnimationJobRequest,
        CreateMediaConcatJobRequest, CreateMediaDigitalWatermarkJobRequest,
        CreateMediaDnaJobRequest, CreateMediaExtractDigitalWatermarkJobRequest,
        CreateMediaInfoJobRequest, CreateMediaQualityEstimateJobRequest,
        CreateMediaSegmentJobRequest, CreateMediaSmartCoverJobRequest,
        CreateMediaSnapshotJobRequest, CreateMediaSplitVideoPartsJobRequest,
        CreateMediaStreamExtractJobRequest, CreateMediaTranscodeJobRequest,
        CreateMediaVideoEnhanceJobRequest, CreateMediaVideoMontageJobRequest,
        CreateMediaVideoSynthesisJobRequest, CreateMediaVideoTagJobRequest,
        CreateMediaWatermarkJobRequest, DescribeDnaDbFilesOptions, UpdateMediaQueueRequest,
    },
    ensure_non_empty_str,
};

fn ensure_opt_non_empty(value: Option<&str>, field: &str) -> CosResult<()> {
    ensure_non_empty_str(value.unwrap_or(""), field)
}

fn ensure_template_or_inline(
    template_id: Option<&str>,
    has_inline: bool,
    message: &str,
) -> CosResult<()> {
    if template_id.is_none_or(|s| s.is_empty()) && !has_inline {
        return Err(CosError::InvalidParameter(message.into()));
    }
    Ok(())
}

fn ensure_output_present<T>(output: &Option<T>) -> CosResult<()> {
    if output.is_none() {
        return Err(CosError::InvalidParameter(
            "Operation.Output is required".into(),
        ));
    }
    Ok(())
}

impl Validate for UpdateMediaQueueRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.state, "State")?;
        Ok(())
    }
}

impl Validate for DescribeDnaDbFilesOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.dna_db_id, "dnaDbId")?;
        Ok(())
    }
}

impl Validate for CreateMediaTranscodeJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_template_or_inline(
            self.operation.template_id.as_deref(),
            self.operation.transcode.is_some(),
            "Operation.TemplateId or Operation.Transcode is required",
        )?;
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaInfoJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        Ok(())
    }
}

impl Validate for CreateGeneratePlayListJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_opt_non_empty(
            self.operation.output.object.as_deref(),
            "Operation.Output.Object",
        )
    }
}

impl Validate for CreateMediaSegmentJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self
            .operation
            .segment
            .format
            .as_ref()
            .is_none_or(|s| s.is_empty())
            && self
                .operation
                .segment
                .duration
                .as_ref()
                .is_none_or(|s| s.is_empty())
            && self.operation.segment.aigc_metadata.is_none()
        {
            return Err(CosError::InvalidParameter(
                "Segment.Format, Duration or AIGCMetadata is required".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for CreateMediaDnaJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(&self.operation.dna_config.rule_type, "DnaConfig.RuleType")?;
        ensure_non_empty_str(&self.operation.dna_config.dna_db_id, "DnaConfig.DnaDbId")?;
        Ok(())
    }
}

impl Validate for CreateMediaStreamExtractJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_opt_non_empty(
            self.operation.output.region.as_deref(),
            "Operation.Output.Region",
        )?;
        ensure_opt_non_empty(
            self.operation.output.bucket_id.as_deref(),
            "Operation.Output.BucketId",
        )?;
        if self.operation.output.stream_extract.is_empty() {
            return Err(CosError::InvalidParameter(
                "Operation.Output.StreamExtract is required".into(),
            ));
        }
        for (i, item) in self.operation.output.stream_extract.iter().enumerate() {
            ensure_non_empty_str(&item.index, &format!("StreamExtract[{i}].Index"))?;
            ensure_non_empty_str(&item.object, &format!("StreamExtract[{i}].Object"))?;
        }
        Ok(())
    }
}

impl Validate for CreateMediaConcatJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_template_or_inline(
            self.operation.template_id.as_deref(),
            self.operation.concat_template.is_some(),
            "Operation.TemplateId or Operation.ConcatTemplate is required",
        )?;
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaVideoMontageJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        let has_object = self.input.object.as_ref().is_some_and(|s| !s.is_empty());
        let has_url = self.input.url.as_ref().is_some_and(|s| !s.is_empty());
        if !has_object && !has_url {
            return Err(CosError::InvalidParameter(
                "Input.Object or Input.Url is required".into(),
            ));
        }
        ensure_template_or_inline(
            self.operation.template_id.as_deref(),
            self.operation.video_montage.is_some(),
            "Operation.TemplateId or Operation.VideoMontage is required",
        )?;
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaSnapshotJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_template_or_inline(
            self.operation.template_id.as_deref(),
            self.operation.snapshot.is_some(),
            "Operation.TemplateId or Operation.Snapshot is required",
        )?;
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaVideoEnhanceJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_template_or_inline(
            self.operation.template_id.as_deref(),
            self.operation.video_enhance.is_some(),
            "Operation.TemplateId or Operation.VideoEnhance is required",
        )?;
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaWatermarkJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        if self.operation.watermark_template_id.is_empty() && self.operation.watermark.is_empty() {
            return Err(CosError::InvalidParameter(
                "Operation.WatermarkTemplateId or Operation.Watermark is required".into(),
            ));
        }
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaVideoTagJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(&self.operation.video_tag.scenario, "VideoTag.Scenario")?;
        Ok(())
    }
}

impl Validate for CreateMediaQualityEstimateJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        Ok(())
    }
}

impl Validate for CreateMediaAnimationJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_template_or_inline(
            self.operation.template_id.as_deref(),
            self.operation.animation.is_some(),
            "Operation.TemplateId or Operation.Animation is required",
        )?;
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaDigitalWatermarkJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &self.operation.digital_watermark.message,
            "DigitalWatermark.Message",
        )?;
        ensure_opt_non_empty(
            self.operation.digital_watermark.r#type.as_deref(),
            "DigitalWatermark.Type",
        )?;
        ensure_opt_non_empty(
            self.operation.digital_watermark.version.as_deref(),
            "DigitalWatermark.Version",
        )?;
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaExtractDigitalWatermarkJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &self.operation.extract_digital_watermark.r#type,
            "ExtractDigitalWatermark.Type",
        )?;
        ensure_non_empty_str(
            &self.operation.extract_digital_watermark.version,
            "ExtractDigitalWatermark.Version",
        )?;
        Ok(())
    }
}

impl Validate for CreateMediaSplitVideoPartsJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(
            &self.operation.split_video_parts.mode,
            "SplitVideoParts.Mode",
        )?;
        Ok(())
    }
}

impl Validate for CreateMediaSmartCoverJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_template_or_inline(
            self.operation.template_id.as_deref(),
            self.operation.smart_cover.is_some(),
            "Operation.TemplateId or Operation.SmartCover is required",
        )?;
        ensure_output_present(&self.operation.output)
    }
}

impl Validate for CreateMediaVideoSynthesisJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        if self.operation.video_synthesis.splice_info.is_empty() {
            return Err(CosError::InvalidParameter(
                "Operation.VideoSynthesis.SpliceInfo is required".into(),
            ));
        }
        ensure_template_or_inline(
            self.operation.transcode_template_id.as_deref(),
            self.operation.transcode.is_some(),
            "Operation.TranscodeTemplateId or Operation.Transcode is required",
        )?;
        ensure_output_present(&self.operation.output)
    }
}
