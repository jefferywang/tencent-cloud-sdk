//! CI 请求校验

use crate::{
    CosResult, Validate, ci::CreateVideoAuditingJobRequest, ensure_in_range, ensure_one_of,
};

use super::helpers::*;

impl Validate for CreateVideoAuditingJobRequest {
    fn validate(&self) -> CosResult<()> {
        validate_video_input(&self.input)?;

        let snapshot = &self.conf.snapshot;
        ensure_in_range(&snapshot.count, 1..=10000, "Conf.Snapshot.Count")?;
        if let Some(mode) = snapshot.mode.as_deref() {
            ensure_one_of(mode, &["Interval", "Average", "Fps"], "Conf.Snapshot.Mode")?;
        }
        if let Some(interval) = snapshot.time_interval
            && !(interval > 0.0 && interval <= 60.0)
        {
            return Err(crate::CosError::InvalidParameter(
                "Conf.Snapshot.TimeInterval must be in (0, 60]".into(),
            ));
        }

        if let Some(callback) = self.conf.callback.as_deref() {
            ensure_http_callback(callback, "Conf.Callback")?;
        }
        if let Some(version) = self.conf.callback_version.as_deref() {
            ensure_one_of(version, &["Simple", "Detail"], "Conf.CallbackVersion")?;
        }
        if let Some(detect) = self.conf.detect_content {
            ensure_in_range(&detect, 0..=1, "Conf.DetectContent")?;
        }
        if let Some(callback_type) = self.conf.callback_type {
            ensure_in_range(&callback_type, 1..=2, "Conf.CallbackType")?;
        }
        if let Some(freeze) = &self.conf.freeze {
            if let Some(score) = freeze.porn_score {
                ensure_in_range(&score, 0..=100, "Conf.Freeze.PornScore")?;
            }
            if let Some(score) = freeze.ads_score {
                ensure_in_range(&score, 0..=100, "Conf.Freeze.AdsScore")?;
            }
        }
        Ok(())
    }
}
