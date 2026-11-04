//! CI 请求校验

use crate::{
    CosResult, Validate,
    ci::{
        CreateInventoryTriggerJobRequest, CreateMediaWorkflowRequest, CreateVirusJobRequest,
        DescribeInventoryTriggerJobsOptions, DescribeMediaJobsOptions,
        DescribeMediaTemplatesOptions, DescribeMediaWorkflowExecutionsOptions,
        TriggerMediaWorkflowOptions,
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
