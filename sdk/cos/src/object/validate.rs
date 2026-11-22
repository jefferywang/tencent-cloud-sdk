//! Object 请求体 / 选项的 [`Validate`] 实现

use crate::{
    CosResult, Validate, ensure_exclusive, ensure_in_range, ensure_len_range, ensure_max_len,
    ensure_non_empty_str, ensure_one_of,
    object::{
        AccessControlPolicy, CompleteMultipartUploadRequest, DeleteMultipleObjectsRequest,
        ListMultipartUploadsOptions, ListPartsOptions, ObjectPutAclOptions, ObjectRetention,
        RestoreObjectRequest, Tagging,
    },
};

impl Validate for AccessControlPolicy {
    fn validate(&self) -> CosResult<()> {
        ensure_max_len(&self.access_control_list.grants, 100, "AccessControlList")?;
        Ok(())
    }
}

impl Validate for ObjectPutAclOptions {
    fn validate(&self) -> CosResult<()> {
        let has_policy = self.access_control_policy.is_some();
        let has_headers = self.acl.as_ref().is_some_and(|a| !a.is_empty());
        ensure_exclusive(
            has_policy,
            has_headers,
            "put_acl requires either ACL headers or AccessControlPolicy body, exclusive",
        )?;
        if let Some(policy) = self.access_control_policy.as_ref() {
            policy.validate()?;
        }
        Ok(())
    }
}

impl Validate for DeleteMultipleObjectsRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_len_range(&self.objects, 1..=1000, "delete_multiple")?;
        Ok(())
    }
}

impl Validate for RestoreObjectRequest {
    fn validate(&self) -> CosResult<()> {
        if let Some(days) = self.days {
            ensure_in_range(&days, 1..=365, "restore days")?;
        }
        Ok(())
    }
}

impl Validate for ObjectRetention {
    fn validate(&self) -> CosResult<()> {
        ensure_one_of(&self.mode, &["COMPLIANCE"], "ObjectRetention.Mode")?;
        ensure_non_empty_str(&self.retain_until_date, "ObjectRetention.RetainUntilDate")?;
        Ok(())
    }
}

impl Validate for CompleteMultipartUploadRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_len_range(&self.parts, 1..=10000, "complete_multipart_upload")?;
        Ok(())
    }
}

impl Validate for ListMultipartUploadsOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(max) = self.max_uploads {
            ensure_in_range(&max, 1..=1000, "max_uploads")?;
        }
        Ok(())
    }
}

impl Validate for ListPartsOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(max) = self.max_parts {
            ensure_in_range(&max, 1..=1000, "max_parts")?;
        }
        Ok(())
    }
}

impl Tagging {
    /// 校验标签集合；`max_tags` 对象侧为 10，存储桶侧为 50
    pub fn validate(&self, max_tags: usize) -> CosResult<()> {
        ensure_max_len(&self.tag_set.tags, max_tags, "tagging")?;
        for tag in &self.tag_set.tags {
            ensure_non_empty_str(&tag.key, "tag key")?;
        }
        Ok(())
    }
}
