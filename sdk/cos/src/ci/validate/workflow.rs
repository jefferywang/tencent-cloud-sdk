//! CI 请求校验

use crate::{
    CosResult, Validate,
    ci::{
        CreateMediaWorkflowRequest, DescribeMediaJobsOptions, DescribeMediaTemplatesOptions,
        DescribeMediaWorkflowExecutionsOptions, TriggerMediaWorkflowOptions,
    },
    ensure_in_range, ensure_max_str_len, ensure_non_empty_str, ensure_one_of,
};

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
