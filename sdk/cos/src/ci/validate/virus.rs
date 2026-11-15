//! CI 请求校验

use crate::{
    CosResult, Validate, ci::CreateVirusJobRequest, ensure_exclusive, ensure_non_empty_str,
    ensure_one_of,
};

impl Validate for CreateVirusJobRequest {
    fn validate(&self) -> CosResult<()> {
        let has_object = self.input.object.as_ref().is_some_and(|s| !s.is_empty());
        let has_url = self.input.url.as_ref().is_some_and(|s| !s.is_empty());
        ensure_exclusive(
            has_object,
            has_url,
            "CreateVirusJobRequest.Input requires either Object or Url, exclusive",
        )?;
        ensure_one_of(&self.conf.detect_type, &["Virus"], "Conf.DetectType")?;
        if let Some(callback) = self.conf.callback.as_deref() {
            ensure_non_empty_str(callback, "Conf.Callback")?;
            if !(callback.starts_with("http://") || callback.starts_with("https://")) {
                return Err(crate::CosError::InvalidParameter(
                    "Conf.Callback must start with http:// or https://".into(),
                ));
            }
        }
        Ok(())
    }
}
