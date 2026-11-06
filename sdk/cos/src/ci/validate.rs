//! CI 请求校验

use crate::{
    CosResult, Validate,
    ci::{
        AuditImageOptions, AuditImagesRequest, CreateInventoryTriggerJobRequest,
        CreateMediaWorkflowRequest, CreateVirusJobRequest, DescribeInventoryTriggerJobsOptions,
        DescribeMediaJobsOptions, DescribeMediaTemplatesOptions,
        DescribeMediaWorkflowExecutionsOptions, ImageAuditingInput,
        ReportImageAuditingBadCaseRequest, TriggerMediaWorkflowOptions,
    },
    ensure_exclusive, ensure_in_range, ensure_max_str_len, ensure_non_empty_str, ensure_one_of,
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

impl Validate for CreateMediaWorkflowRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.media_workflow.name, "MediaWorkflow.Name")?;
        ensure_max_str_len(&self.media_workflow.name, 128, "MediaWorkflow.Name")?;
        if let Some(state) = self.media_workflow.state.as_deref() {
            ensure_one_of(state, &["Active", "Paused"], "MediaWorkflow.State")?;
        }
        if self.media_workflow.topology.dependencies.is_empty() {
            return Err(crate::CosError::InvalidParameter(
                "MediaWorkflow.Topology.Dependencies must not be empty".into(),
            ));
        }
        if self.media_workflow.topology.nodes.is_empty() {
            return Err(crate::CosError::InvalidParameter(
                "MediaWorkflow.Topology.Nodes must not be empty".into(),
            ));
        }
        for (name, node) in self.media_workflow.topology.nodes.iter() {
            ensure_non_empty_str(&node.r#type, &format!("Nodes.{name}.Type"))?;
        }
        Ok(())
    }
}

impl Validate for TriggerMediaWorkflowOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.workflow_id, "workflowId")?;
        ensure_non_empty_str(&self.object, "object")?;
        Ok(())
    }
}

impl Validate for DescribeMediaWorkflowExecutionsOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(order) = self.order_by_time.as_deref() {
            ensure_one_of(order, &["Desc", "Asc"], "orderByTime")?;
        }
        if let Some(size) = self.size.as_deref() {
            let n: i32 = size
                .parse()
                .map_err(|_| crate::CosError::InvalidParameter("size must be an integer".into()))?;
            ensure_in_range(&n, 1..=100, "size")?;
        }
        Ok(())
    }
}

impl Validate for DescribeMediaJobsOptions {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.tag, "tag")?;
        if let Some(order) = self.order_by_time.as_deref() {
            ensure_one_of(order, &["Desc", "Asc"], "orderByTime")?;
        }
        if let Some(size) = self.size {
            ensure_in_range(&size, 1..=100, "size")?;
        }
        Ok(())
    }
}

impl Validate for DescribeMediaTemplatesOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(category) = self.category.as_deref() {
            ensure_one_of(category, &["Official", "Custom"], "category")?;
        }
        if let Some(page_size) = self.page_size {
            ensure_in_range(&page_size, 1..=100, "pageSize")?;
        }
        if let Some(page_number) = self.page_number {
            ensure_in_range(&page_number, 1..=i32::MAX, "pageNumber")?;
        }
        Ok(())
    }
}

impl Validate for CreateInventoryTriggerJobRequest {
    fn validate(&self) -> CosResult<()> {
        ensure_non_empty_str(&self.name, "Name")?;
        ensure_max_str_len(&self.name, 128, "Name")?;
        ensure_one_of(&self.r#type, &["Job", "Workflow"], "Type")?;

        let has_manifest = self.input.manifest.as_ref().is_some_and(|s| !s.is_empty());
        let has_url_file = self.input.url_file.as_ref().is_some_and(|s| !s.is_empty());
        let has_prefix = self.input.prefix.as_ref().is_some_and(|s| !s.is_empty());
        let has_object = self.input.object.as_ref().is_some_and(|s| !s.is_empty());
        if !(has_manifest || has_url_file || has_prefix || has_object) {
            return Err(crate::CosError::InvalidParameter(
                "Input requires at least one of Manifest/UrlFile/Prefix/Object".into(),
            ));
        }

        match self.r#type.as_str() {
            "Job" => {
                let tag = self.operation.tag.as_deref().unwrap_or("");
                ensure_non_empty_str(tag, "Operation.Tag")?;
                let has_template = self
                    .operation
                    .job_param
                    .as_ref()
                    .and_then(|p| p.template_id.as_deref())
                    .is_some_and(|s| !s.is_empty());
                if !has_template {
                    // 允许仅填 JobParam 其它细项，但至少要有 JobParam
                    if self.operation.job_param.is_none() {
                        return Err(crate::CosError::InvalidParameter(
                            "Operation.JobParam is required when Type=Job".into(),
                        ));
                    }
                }
            }
            "Workflow" => {
                let ids = self.operation.workflow_ids.as_deref().unwrap_or("");
                ensure_non_empty_str(ids, "Operation.WorkflowIds")?;
            }
            _ => {}
        }
        Ok(())
    }
}

fn ensure_http_callback(url: &str, field: &str) -> CosResult<()> {
    ensure_non_empty_str(url, field)?;
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(crate::CosError::InvalidParameter(format!(
            "{field} must start with http:// or https://"
        )));
    }
    Ok(())
}

fn ensure_opt_max_len(value: Option<&str>, max: usize, field: &str) -> CosResult<()> {
    if let Some(value) = value {
        ensure_max_str_len(value, max, field)?;
    }
    Ok(())
}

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

fn validate_image_input(input: &ImageAuditingInput, index: usize) -> CosResult<()> {
    let has_content = input.content.as_ref().is_some_and(|s| !s.is_empty());
    let has_object = input.object.as_ref().is_some_and(|s| !s.is_empty());
    let has_url = input.url.as_ref().is_some_and(|s| !s.is_empty());
    if !(has_content || has_object || has_url) {
        return Err(crate::CosError::InvalidParameter(format!(
            "Input[{index}] requires one of Content, Object or Url"
        )));
    }
    ensure_opt_max_len(
        input.data_id.as_deref(),
        512,
        &format!("Input[{index}].DataId"),
    )?;
    if let Some(max_frames) = input.max_frames {
        ensure_in_range(
            &max_frames,
            1..=i32::MAX,
            &format!("Input[{index}].MaxFrames"),
        )?;
    }
    if let Some(flag) = input.large_image_detect {
        ensure_in_range(&flag, 0..=1, &format!("Input[{index}].LargeImageDetect"))?;
    }
    if let Some(info) = &input.user_info {
        for (field, value) in [
            ("TokenId", info.token_id.as_deref()),
            ("Nickname", info.nickname.as_deref()),
            ("DeviceId", info.device_id.as_deref()),
            ("AppId", info.app_id.as_deref()),
            ("Room", info.room.as_deref()),
            ("IP", info.ip.as_deref()),
            ("Type", info.r#type.as_deref()),
            ("ReceiveTokenId", info.receive_token_id.as_deref()),
            ("Gender", info.gender.as_deref()),
            ("Level", info.level.as_deref()),
            ("Role", info.role.as_deref()),
        ] {
            ensure_opt_max_len(value, 128, &format!("Input[{index}].UserInfo.{field}"))?;
        }
    }
    Ok(())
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

impl Validate for DescribeInventoryTriggerJobsOptions {
    fn validate(&self) -> CosResult<()> {
        if let Some(t) = self.r#type.as_deref() {
            ensure_one_of(t, &["Job", "Workflow"], "type")?;
        }
        if let Some(order) = self.order_by_time.as_deref() {
            ensure_one_of(order, &["Desc", "Asc"], "orderByTime")?;
        }
        if let Some(size) = self.size {
            ensure_in_range(&size, 1..=100, "size")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ci::{
        CreateVirusJobConf, CreateVirusJobInput, InventoryTriggerInput, InventoryTriggerJobParam,
        InventoryTriggerOperation, MediaWorkflow, MediaWorkflowNode, MediaWorkflowNodeInput,
        MediaWorkflowTopology, XmlNameMap,
    };

    #[test]
    fn test_create_virus_job_validate() {
        let ok = CreateVirusJobRequest::builder()
            .input(CreateVirusJobInput::builder().object("a.doc").build())
            .conf(CreateVirusJobConf::virus())
            .build();
        assert!(ok.validate().is_ok());

        let both = CreateVirusJobRequest::builder()
            .input(
                CreateVirusJobInput::builder()
                    .object("a.doc")
                    .url("http://example.com/a.doc")
                    .build(),
            )
            .conf(CreateVirusJobConf::virus())
            .build();
        assert!(both.validate().is_err());

        let neither = CreateVirusJobRequest::builder()
            .input(CreateVirusJobInput::builder().build())
            .conf(CreateVirusJobConf::virus())
            .build();
        assert!(neither.validate().is_err());
    }

    #[test]
    fn test_create_media_workflow_validate() {
        let mut deps = XmlNameMap::new();
        deps.insert("Start", "End".into());
        let mut nodes = XmlNameMap::new();
        nodes.insert(
            "Start",
            MediaWorkflowNode::builder()
                .r#type("Start")
                .input(
                    MediaWorkflowNodeInput::builder()
                        .object_prefix("in/")
                        .build(),
                )
                .build(),
        );
        let ok = CreateMediaWorkflowRequest::builder()
            .media_workflow(
                MediaWorkflow::builder()
                    .name("wf")
                    .topology(MediaWorkflowTopology {
                        dependencies: deps,
                        nodes,
                    })
                    .build(),
            )
            .build();
        assert!(ok.validate().is_ok());

        let empty = CreateMediaWorkflowRequest::builder()
            .media_workflow(
                MediaWorkflow::builder()
                    .name("wf")
                    .topology(MediaWorkflowTopology::default())
                    .build(),
            )
            .build();
        assert!(empty.validate().is_err());
    }

    #[test]
    fn test_inventory_trigger_validate() {
        let job = CreateInventoryTriggerJobRequest::builder()
            .name("demo")
            .r#type("Job")
            .input(InventoryTriggerInput::builder().prefix("a/").build())
            .operation(
                InventoryTriggerOperation::builder()
                    .tag("Transcode")
                    .job_param(
                        InventoryTriggerJobParam::builder()
                            .template_id("t1")
                            .build(),
                    )
                    .build(),
            )
            .build();
        assert!(job.validate().is_ok());

        let wf = CreateInventoryTriggerJobRequest::builder()
            .name("demo")
            .r#type("Workflow")
            .input(InventoryTriggerInput::builder().prefix("a/").build())
            .operation(
                InventoryTriggerOperation::builder()
                    .workflow_ids("w1")
                    .build(),
            )
            .build();
        assert!(wf.validate().is_ok());

        let bad = CreateInventoryTriggerJobRequest::builder()
            .name("demo")
            .r#type("Job")
            .input(InventoryTriggerInput::builder().build())
            .operation(
                InventoryTriggerOperation::builder()
                    .tag("Transcode")
                    .build(),
            )
            .build();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn test_audit_image_validate() {
        let ok = AuditImageOptions::builder()
            .object_key("a.jpg")
            .async_mode(0)
            .build();
        assert!(ok.validate().is_ok());

        let url_only = AuditImageOptions::builder()
            .detect_url("https://example.com/a.jpg")
            .build();
        assert!(url_only.validate().is_ok());

        assert!(AuditImageOptions::default().validate().is_err());

        let bad_callback = AuditImageOptions::builder()
            .object_key("a.jpg")
            .callback("ftp://example.com")
            .build();
        assert!(bad_callback.validate().is_err());
    }

    #[test]
    fn test_report_image_bad_case_validate() {
        let ok = ReportImageAuditingBadCaseRequest::builder()
            .content_type(2)
            .url("https://example.com/a.jpg")
            .label("Porn")
            .suggested_label("Normal")
            .build();
        assert!(ok.validate().is_ok());

        let bad = ReportImageAuditingBadCaseRequest::builder()
            .content_type(1)
            .url("https://example.com/a.jpg")
            .label("Porn")
            .suggested_label("Normal")
            .build();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn test_describe_media_jobs_validate() {
        let ok = DescribeMediaJobsOptions::builder()
            .tag("Transcode")
            .size(10)
            .build();
        assert!(ok.validate().is_ok());

        let bad = DescribeMediaJobsOptions::builder()
            .tag("Transcode")
            .size(101)
            .build();
        assert!(bad.validate().is_err());
    }
}
