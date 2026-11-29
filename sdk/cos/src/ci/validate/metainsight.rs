//! MetaInsight 请求校验

use crate::{
    CosResult, Validate, ci, ensure_in_range, ensure_max_str_len, ensure_non_empty_str,
    ensure_one_of,
};

fn ensure_dataset_name(name: &str) -> CosResult<()> {
    ensure_non_empty_str(name, "DatasetName")?;
    ensure_max_str_len(name, 64, "DatasetName")?;
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Ok(());
    };
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return Err(crate::CosError::InvalidParameter(
            "DatasetName must start with a lowercase letter or digit".into(),
        ));
    }
    if !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        return Err(crate::CosError::InvalidParameter(
            "DatasetName may only contain lowercase letters, digits and hyphen".into(),
        ));
    }
    Ok(())
}

fn ensure_cos_uri(uri: &str, field: &str) -> CosResult<()> {
    ensure_non_empty_str(uri, field)?;
    if !uri.starts_with("cos://") {
        return Err(crate::CosError::InvalidParameter(format!(
            "{field} must start with cos://"
        )));
    }
    Ok(())
}

impl Validate for ci::CreateDatasetRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        if let Some(desc) = &self.description {
            ensure_max_str_len(desc, 256, "Description")?;
        }
        if let Some(version) = &self.version {
            ensure_one_of(version, &["basic", "standard"], "Version")?;
        }
        Ok(())
    }
}

impl Validate for ci::UpdateDatasetRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)
    }
}

impl Validate for ci::DeleteDatasetRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)
    }
}

impl Validate for ci::DescribeDatasetOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)
    }
}

impl Validate for ci::CreateDatasetBindingRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "URI")
    }
}

impl Validate for ci::DeleteDatasetBindingRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "URI")
    }
}

impl Validate for ci::DescribeDatasetBindingOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "uri")
    }
}

impl Validate for ci::DescribeDatasetBindingsOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)
    }
}

impl Validate for ci::CreateFileMetaIndexRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.file.uri, "File.URI")
    }
}

impl Validate for ci::UpdateFileMetaIndexRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.file.uri, "File.URI")
    }
}

impl Validate for ci::DeleteFileMetaIndexRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "URI")
    }
}

impl Validate for ci::DescribeFileMetaIndexOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "uri")
    }
}

impl Validate for ci::DatasetSimpleQueryRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)
    }
}

impl Validate for ci::DatasetFaceSearchRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "URI")?;
        if let Some(n) = self.max_face_num {
            ensure_in_range(&n, 0..=10, "MaxFaceNum")?;
        }
        if let Some(n) = self.limit {
            ensure_in_range(&n, 1..=100, "Limit")?;
        }
        Ok(())
    }
}

impl Validate for ci::DatasetSearchImageRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        let mode = self.mode.as_deref().unwrap_or("pic");
        ensure_one_of(mode, &["pic", "text"], "Mode")?;
        match mode {
            "text" => {
                let text = self.text.as_deref().unwrap_or("");
                ensure_non_empty_str(text, "Text")?;
                ensure_max_str_len(text, 60, "Text")?;
            }
            _ => {
                ensure_cos_uri(self.uri.as_deref().unwrap_or(""), "URI")?;
            }
        }
        if let Some(n) = self.limit {
            ensure_in_range(&n, 1..=100, "Limit")?;
        }
        if let Some(n) = self.match_threshold {
            ensure_in_range(&n, 0..=100, "MatchThreshold")?;
        }
        Ok(())
    }
}

impl Validate for ci::DatasetHybridSearchRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_non_empty_str(&self.templates, "Templates")?;
        if let Some(text) = &self.search_text {
            ensure_max_str_len(text, 60, "SearchText")?;
        }
        Ok(())
    }
}

impl Validate for ci::CreateDatasetExportRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_dataset_name(&self.dataset_name)?;
        if self.export_job_type.unwrap_or(1) == 1 && self.output.is_none() {
            return Err(crate::CosError::InvalidParameter(
                "Output is required when ExportJobType is 1".into(),
            ));
        }
        Ok(())
    }
}

impl Validate for ci::DescribeDatasetExportOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_non_empty_str(&self.job_id, "jobid")
    }
}

impl Validate for ci::ListDatasetExportOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)
    }
}

impl Validate for ci::CancelDatasetExportRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_non_empty_str(&self.job_id, "JobId")
    }
}

impl Validate for ci::GetAiMediaInfoRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "URI")
    }
}

impl Validate for ci::MediaFaceSearchRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "URI")
    }
}

impl Validate for ci::MediaFaceClipSearchRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_dataset_name(&self.dataset_name)?;
        ensure_cos_uri(&self.uri, "URI")?;
        ensure_non_empty_str(&self.face_id, "FaceId")
    }
}
