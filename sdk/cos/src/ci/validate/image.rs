//! CI 请求校验

use crate::{
    CosResult, Validate,
    ci::{AuditImageOptions, AuditImagesRequest, ReportImageAuditingBadCaseRequest},
    ensure_in_range, ensure_non_empty_str,
};

use super::helpers::*;

impl Validate for AuditImageOptions {
    fn validate(&self) -> CosResult<()> {
        let has_object = self
            .object_key
            .as_ref()
            .is_some_and(|s| !s.trim().is_empty());
        let has_url = self.detect_url.as_ref().is_some_and(|s| !s.is_empty());
        if !has_object && !has_url {
            return Err(crate::CosError::InvalidParameter(
                "AuditImageOptions requires object_key or detect_url".into(),
            ));
        }
        ensure_opt_max_len(self.data_id.as_deref(), 512, "dataid")?;
        if let Some(interval) = self.interval {
            ensure_in_range(&interval, 0..=i32::MAX, "interval")?;
        }
        if let Some(max_frames) = self.max_frames {
            ensure_in_range(&max_frames, 1..=i32::MAX, "max-frames")?;
        }
        if let Some(flag) = self.large_image_detect {
            ensure_in_range(&flag, 0..=1, "large-image-detect")?;
        }
        if let Some(mode) = self.async_mode {
            ensure_in_range(&mode, 0..=1, "async")?;
        }
        if let Some(callback) = self.callback.as_deref() {
            ensure_http_callback(callback, "callback")?;
        }
        Ok(())
    }
}

impl Validate for AuditImagesRequest {
    fn validate(&self) -> CosResult<()> {
        if self.input.is_empty() {
            return Err(crate::CosError::InvalidParameter(
                "Input requires at least one image".into(),
            ));
        }
        for (i, input) in self.input.iter().enumerate() {
            validate_image_input(input, i)?;
        }
        if let Some(conf) = &self.conf {
            if let Some(mode) = conf.async_mode {
                ensure_in_range(&mode, 0..=1, "Conf.Async")?;
            }
            if let Some(callback) = conf.callback.as_deref() {
                ensure_http_callback(callback, "Conf.Callback")?;
            }
            if let Some(freeze) = &conf.freeze {
                if let Some(score) = freeze.porn_score {
                    ensure_in_range(&score, 0..=100, "Conf.Freeze.PornScore")?;
                }
                if let Some(score) = freeze.ads_score {
                    ensure_in_range(&score, 0..=100, "Conf.Freeze.AdsScore")?;
                }
            }
        }
        Ok(())
    }
}

impl Validate for ReportImageAuditingBadCaseRequest {
    fn validate(&self) -> CosResult<()> {
        if self.content_type != 2 {
            return Err(crate::CosError::InvalidParameter(
                "ContentType must be 2 for image bad case".into(),
            ));
        }
        let url = self.url.as_deref().unwrap_or("");
        ensure_http_callback(url, "Url")?;
        ensure_non_empty_str(&self.label, "Label")?;
        ensure_non_empty_str(&self.suggested_label, "SuggestedLabel")?;
        Ok(())
    }
}
