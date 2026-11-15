//! CI 请求校验

use crate::{
    CosResult, Validate, ci::CreateAudioAuditingJobRequest, ensure_in_range, ensure_one_of,
};

use super::helpers::*;

impl Validate for CreateAudioAuditingJobRequest {
    fn validate(&self) -> CosResult<()> {
        validate_audio_input(&self.input)?;
        if let Some(conf) = &self.conf {
            if let Some(callback) = conf.callback.as_deref() {
                ensure_http_callback(callback, "Conf.Callback")?;
            }
            if let Some(version) = conf.callback_version.as_deref() {
                ensure_one_of(version, &["Simple", "Detail"], "Conf.CallbackVersion")?;
            }
            if let Some(callback_type) = conf.callback_type {
                ensure_in_range(&callback_type, 1..=2, "Conf.CallbackType")?;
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
