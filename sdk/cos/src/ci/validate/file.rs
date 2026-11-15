//! 文件处理请求校验

use crate::{
    CosError, CosResult, Validate,
    ci::{
        CreateFileCompressJobRequest, CreateFileHashCodeJobRequest, CreateFileUncompressJobRequest,
        UpdateFileQueueRequest,
    },
    ensure_non_empty_str,
};

impl Validate for UpdateFileQueueRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_non_empty_str(&self.state, "State")?;
        Ok(())
    }
}

impl Validate for CreateFileHashCodeJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(&self.operation.file_hash_code_config.r#type, "Type")?;
        Ok(())
    }
}

impl Validate for CreateFileUncompressJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.input.object, "Input.Object")?;
        ensure_non_empty_str(
            self.operation.output.region.as_deref().unwrap_or(""),
            "Output.Region",
        )?;
        ensure_non_empty_str(
            self.operation.output.bucket.as_deref().unwrap_or(""),
            "Output.Bucket",
        )?;
        Ok(())
    }
}

impl Validate for CreateFileCompressJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "Tag")?;
        ensure_non_empty_str(&self.operation.file_compress_config.format, "Format")?;
        ensure_non_empty_str(&self.operation.file_compress_config.flatten, "Flatten")?;
        let cfg = &self.operation.file_compress_config;
        let has_source = cfg.url_list.as_ref().is_some_and(|s| !s.is_empty())
            || cfg.prefix.as_ref().is_some_and(|s| !s.is_empty())
            || !cfg.key_config.is_empty();
        if !has_source {
            return Err(CosError::InvalidParameter(
                "FileCompressConfig.UrlList, Prefix or KeyConfig is required".into(),
            ));
        }
        ensure_non_empty_str(
            self.operation.output.region.as_deref().unwrap_or(""),
            "Output.Region",
        )?;
        ensure_non_empty_str(
            self.operation.output.bucket.as_deref().unwrap_or(""),
            "Output.Bucket",
        )?;
        ensure_non_empty_str(
            self.operation.output.object.as_deref().unwrap_or(""),
            "Output.Object",
        )?;
        Ok(())
    }
}
