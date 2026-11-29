//! 媒体工作流 API

use http::Method;

use super::super::CiService;
use super::*;
use crate::{CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_non_empty_str};

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 媒体工作流
    // -----------------------------------------------------------------------

    /// 创建媒体工作流
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113261>
    /// - CI：<https://cloud.tencent.com/document/product/460/76856>
    pub async fn create_media_workflow(
        &self,
        req: CreateMediaWorkflowRequest,
    ) -> CosResult<CosResponse<CreateMediaWorkflowResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("workflow")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 查询媒体工作流
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113262>
    /// - CI：<https://cloud.tencent.com/document/product/460/76857>
    pub async fn describe_media_workflows(
        &self,
        opt: Option<DescribeMediaWorkflowsOptions>,
    ) -> CosResult<CosResponse<DescribeMediaWorkflowsResult>> {
        let url = self.client.make_ci_url("workflow")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 删除媒体工作流（需先暂停）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113263>
    /// - CI：<https://cloud.tencent.com/document/product/460/76860>
    pub async fn delete_media_workflow(
        &self,
        workflow_id: impl Into<String>,
    ) -> CosResult<CosResponse<DeleteMediaWorkflowResult>> {
        let workflow_id = workflow_id.into();
        ensure_non_empty_str(&workflow_id, "workflow_id")?;

        let url = self
            .client
            .make_ci_url(&format!("workflow/{workflow_id}"))?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 更新媒体工作流
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113264>
    /// - CI：<https://cloud.tencent.com/document/product/460/76861>
    pub async fn update_media_workflow(
        &self,
        workflow_id: impl Into<String>,
        req: CreateMediaWorkflowRequest,
    ) -> CosResult<CosResponse<CreateMediaWorkflowResult>> {
        let workflow_id = workflow_id.into();
        ensure_non_empty_str(&workflow_id, "workflow_id")?;
        req.validate()?;

        let url = self
            .client
            .make_ci_url(&format!("workflow/{workflow_id}"))?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 暂停媒体工作流（`PUT /workflow/{id}?paused`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113264>
    /// - CI：<https://cloud.tencent.com/document/product/460/76861>
    pub async fn pause_media_workflow(
        &self,
        workflow_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        self.set_media_workflow_state(workflow_id, "paused").await
    }

    /// 启用媒体工作流（`PUT /workflow/{id}?active`）
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113264>
    /// - CI：<https://cloud.tencent.com/document/product/460/76861>
    pub async fn active_media_workflow(
        &self,
        workflow_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        self.set_media_workflow_state(workflow_id, "active").await
    }

    /// 测试（手动触发）媒体工作流
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113265>
    /// - CI：<https://cloud.tencent.com/document/product/460/76864>
    pub async fn trigger_media_workflow(
        &self,
        opt: TriggerMediaWorkflowOptions,
    ) -> CosResult<CosResponse<TriggerMediaWorkflowResult>> {
        opt.validate()?;

        let url = self.client.make_ci_url("triggerworkflow")?;
        let parts = RequestParts::from_options(Some(&opt))?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 获取工作流实例详情
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113268>
    /// - CI：<https://cloud.tencent.com/document/product/460/80044>
    pub async fn describe_media_workflow_execution(
        &self,
        run_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaWorkflowExecutionResult>> {
        let run_id = run_id.into();
        ensure_non_empty_str(&run_id, "run_id")?;

        let url = self
            .client
            .make_ci_url(&format!("workflowexecution/{run_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 获取工作流实例列表
    ///
    /// 官方文档：
    /// - COS：<https://cloud.tencent.com/document/product/436/113269>
    /// - CI：<https://cloud.tencent.com/document/product/460/80050>
    pub async fn describe_media_workflow_executions(
        &self,
        opt: Option<DescribeMediaWorkflowExecutionsOptions>,
    ) -> CosResult<CosResponse<DescribeMediaWorkflowExecutionsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let url = self.client.make_ci_url("workflowexecution")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    async fn set_media_workflow_state(
        &self,
        workflow_id: impl Into<String>,
        flag: &'static str,
    ) -> CosResult<CosResponse<()>> {
        let workflow_id = workflow_id.into();
        ensure_non_empty_str(&workflow_id, "workflow_id")?;

        let url = self
            .client
            .make_ci_url(&format!("workflow/{workflow_id}"))?;
        let mut parts = RequestParts::default();
        parts.insert_query(flag, "");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }
}
