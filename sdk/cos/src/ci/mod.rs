//! 数据万象（CI）服务
//!
//! Host 为 `{bucket}.ci.{region}.myqcloud.com`，由 [`BaseUrl::from_bucket_info`](crate::BaseUrl::from_bucket_info)
//! 自动配置 `ci_url`。通过 [`CosClient::ci`](crate::CosClient::ci) 调用。
//!
//! # 能力清单
//!
//! | 类别 | 方法 |
//! |------|------|
//! | 病毒检测 | [`create_virus_job`](CiService::create_virus_job) / [`describe_virus_job`](CiService::describe_virus_job) |
//! | 媒体工作流 | [`create_media_workflow`](CiService::create_media_workflow) / [`describe_media_workflows`](CiService::describe_media_workflows) / [`update_media_workflow`](CiService::update_media_workflow) / [`delete_media_workflow`](CiService::delete_media_workflow) / [`pause_media_workflow`](CiService::pause_media_workflow) / [`active_media_workflow`](CiService::active_media_workflow) / [`trigger_media_workflow`](CiService::trigger_media_workflow) / [`describe_media_workflow_execution`](CiService::describe_media_workflow_execution) / [`describe_media_workflow_executions`](CiService::describe_media_workflow_executions) |
//! | 媒体任务 / 模板 | [`describe_media_job`](CiService::describe_media_job) / [`describe_media_jobs`](CiService::describe_media_jobs) / [`cancel_media_job`](CiService::cancel_media_job) / [`describe_media_templates`](CiService::describe_media_templates) / [`delete_media_template`](CiService::delete_media_template) |
//! | 清单触发 | [`create_inventory_trigger_job`](CiService::create_inventory_trigger_job) / [`describe_inventory_trigger_job`](CiService::describe_inventory_trigger_job) / [`describe_inventory_trigger_jobs`](CiService::describe_inventory_trigger_jobs) / [`cancel_inventory_trigger_job`](CiService::cancel_inventory_trigger_job) |
//! | 图片审核 | [`audit_image`](CiService::audit_image) / [`audit_images`](CiService::audit_images) / [`describe_image_auditing_job`](CiService::describe_image_auditing_job) / [`report_image_auditing_bad_case`](CiService::report_image_auditing_bad_case) |
//! | 视频 / 直播审核 | [`create_video_auditing_job`](CiService::create_video_auditing_job) / [`describe_video_auditing_job`](CiService::describe_video_auditing_job) / [`create_live_auditing_job`](CiService::create_live_auditing_job) / [`cancel_live_auditing_job`](CiService::cancel_live_auditing_job) / [`describe_live_auditing_job`](CiService::describe_live_auditing_job) |
//! | 音频 / 文本审核 | [`create_audio_auditing_job`](CiService::create_audio_auditing_job) / [`describe_audio_auditing_job`](CiService::describe_audio_auditing_job) / [`audit_text`](CiService::audit_text) / [`create_text_auditing_job`](CiService::create_text_auditing_job) / [`describe_text_auditing_job`](CiService::describe_text_auditing_job) / [`report_text_auditing_bad_case`](CiService::report_text_auditing_bad_case) |
//! | 文档 / 网页审核 | [`create_document_auditing_job`](CiService::create_document_auditing_job) / [`describe_document_auditing_job`](CiService::describe_document_auditing_job) / [`create_webpage_auditing_job`](CiService::create_webpage_auditing_job) / [`describe_webpage_auditing_job`](CiService::describe_webpage_auditing_job) |
//!
//! # 回调类型索引
//!
//! 业务侧接收 CI 回调时，按模态选用下列类型反序列化（详见各子模块「回调结构」小节）：
//!
//! | 模态 | Simple | Detail / 固定结构 |
//! |------|--------|-------------------|
//! | 图片 | [`ImageAuditingSimpleCallback`] | [`ImageAuditingDetailCallback`] |
//! | 视频 | [`VideoAuditingSimpleCallback`] | [`VideoAuditingDetailCallback`] |
//! | 直播 | [`LiveAuditingSimpleCallback`] | [`LiveAuditingDetailCallback`] |
//! | 音频 | [`AudioAuditingSimpleCallback`] | [`AudioAuditingDetailCallback`] |
//! | 文本 | [`TextAuditingSimpleCallback`] | [`TextAuditingDetailCallback`] |
//! | 文档 | — | [`DocumentAuditingCallback`] |
//! | 网页 | — | [`WebpageAuditingCallback`] |
//! | 媒体工作流 | — | [`MediaWorkflowCallback`]（XML） |
//!
//! 图片 / 视频 / 直播 / 音频 / 文本通过 `Conf.CallbackVersion`（请求头
//! `X-Ci-Content-Version`）区分 Simple / Detail；文档与网页无该字段，回调形态固定。
//!
//! # 简单用法
//!
//! ```no_run
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_cos::ci::{AuditTextInput, AuditTextRequest};
//! use tencent_cloud_cos::{BaseUrl, CosClient, Region};
//!
//! # async fn example() -> tencent_cloud_cos::CosResult<()> {
//! let client = CosClient::builder()
//!     .credential(
//!         Credential::builder()
//!             .secret_id("AKIDxxxxxxxx")
//!             .secret_key("xxxxxxxx")
//!             .build(),
//!     )
//!     .base_url(BaseUrl::from_bucket_info(
//!         "examplebucket-1250000000",
//!         Region::Shanghai,
//!         true,
//!     ))
//!     .build()?;
//!
//! // 文本同步审核（Content 为 Base64）
//! let req = AuditTextRequest::builder()
//!     .input(AuditTextInput::builder().content("aGVsbG8=").build())
//!     .build();
//! let resp = client.ci().audit_text(req).await?;
//! println!("state = {:?}", resp.data.jobs_detail.state);
//! # Ok(())
//! # }
//! ```
//!
//! 官方文档：<https://cloud.tencent.com/document/product/460>

mod audio_auditing;
mod document_auditing;
mod image_auditing;
mod inventory_trigger;
mod job;
mod live_auditing;
mod shared;
mod template;
mod text_auditing;
mod types;
mod validate;
mod video_auditing;
mod webpage_auditing;
mod workflow;
mod xml_map;

pub use audio_auditing::*;
pub use document_auditing::*;
pub use image_auditing::*;
pub use inventory_trigger::*;
pub use job::*;
pub use live_auditing::*;
pub use shared::*;
pub use template::*;
pub use text_auditing::*;
pub use types::*;
pub use video_auditing::*;
pub use webpage_auditing::*;
pub use workflow::*;
pub use xml_map::XmlNameMap;

use http::Method;

use crate::{
    CosRequest, CosResponse, CosResult, RequestParts, Validate, ensure_non_empty_str,
    helper::md5_base64,
};

use self::validate::validate_video_auditing_job_ids;

use super::CosClient;

/// 数据万象（CI）服务
///
/// 通过 `client.ci()` 获取。
pub struct CiService<'a> {
    pub(crate) client: &'a CosClient,
}

impl<'a> CiService<'a> {
    // -----------------------------------------------------------------------
    // 病毒检测
    // -----------------------------------------------------------------------

    /// 提交病毒检测任务
    ///
    /// 对应 CI API: 提交病毒检测任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/63961>
    ///
    /// 异步接口；提交后通过 [`describe_virus_job`](Self::describe_virus_job) 查询结果。
    /// SDK 会自动计算并设置 `Content-MD5`。
    pub async fn create_virus_job(
        &self,
        req: CreateVirusJobRequest,
    ) -> CosResult<CosResponse<CreateVirusJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("virus/detect")?;
        let mut parts = RequestParts::default();
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }

    /// 查询病毒检测任务结果
    ///
    /// 对应 CI API: 查询病毒检测任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/63962>
    pub async fn describe_virus_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeVirusJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self.client.make_ci_url(&format!("virus/detect/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 媒体工作流
    // -----------------------------------------------------------------------

    /// 创建媒体工作流
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113261>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113262>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113263>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113264>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113264>
    pub async fn pause_media_workflow(
        &self,
        workflow_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        self.set_media_workflow_state(workflow_id, "paused").await
    }

    /// 启用媒体工作流（`PUT /workflow/{id}?active`）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113264>
    pub async fn active_media_workflow(
        &self,
        workflow_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        self.set_media_workflow_state(workflow_id, "active").await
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

    /// 测试（手动触发）媒体工作流
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113265>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113268>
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
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113269>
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

    // -----------------------------------------------------------------------
    // 媒体任务
    // -----------------------------------------------------------------------

    /// 取消媒体任务（仅未执行任务可取消；最多 10 个 ID，逗号分隔）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120620>
    pub async fn cancel_media_job(&self, job_ids: impl Into<String>) -> CosResult<CosResponse<()>> {
        let job_ids = job_ids.into();
        ensure_non_empty_str(&job_ids, "job_ids")?;

        let url = self.client.make_ci_url(&format!("jobs/{job_ids}"))?;
        let mut parts = RequestParts::default();
        parts.insert_query("cancel", "");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 查询指定媒体任务（最多 10 个同类型 JobId，逗号分隔）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120621>
    pub async fn describe_media_job(
        &self,
        job_ids: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeMediaJobResult>> {
        let job_ids = job_ids.into();
        ensure_non_empty_str(&job_ids, "job_ids")?;

        let url = self.client.make_ci_url(&format!("jobs/{job_ids}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 获取符合条件的媒体任务列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/120622>
    pub async fn describe_media_jobs(
        &self,
        opt: DescribeMediaJobsOptions,
    ) -> CosResult<CosResponse<DescribeMediaJobsResult>> {
        opt.validate()?;

        let url = self.client.make_ci_url("jobs")?;
        let parts = RequestParts::from_options(Some(&opt))?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 媒体模板
    // -----------------------------------------------------------------------

    /// 删除媒体模板
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121194>
    pub async fn delete_media_template(
        &self,
        template_id: impl Into<String>,
    ) -> CosResult<CosResponse<DeleteMediaTemplateResult>> {
        let template_id = template_id.into();
        ensure_non_empty_str(&template_id, "template_id")?;

        let url = self
            .client
            .make_ci_url(&format!("template/{template_id}"))?;
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }

    /// 查询媒体模板
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121195>
    pub async fn describe_media_templates(
        &self,
        opt: Option<DescribeMediaTemplatesOptions>,
    ) -> CosResult<CosResponse<DescribeMediaTemplatesResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let url = self.client.make_ci_url("template")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 存量触发任务
    // -----------------------------------------------------------------------

    /// 创建存量触发任务（独立节点 `Type=Job` 或工作流 `Type=Workflow`）
    ///
    /// 官方文档：
    /// - <https://cloud.tencent.com/document/product/436/113271>
    /// - <https://cloud.tencent.com/document/product/436/113272>
    pub async fn create_inventory_trigger_job(
        &self,
        req: CreateInventoryTriggerJobRequest,
    ) -> CosResult<CosResponse<CreateInventoryTriggerJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("inventorytriggerjob")?;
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

    /// 取消存量触发任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113273>
    pub async fn cancel_inventory_trigger_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("inventorytriggerjob/{job_id}"))?;
        let mut parts = RequestParts::default();
        parts.insert_query("cancel", "");
        let request = CosRequest::builder()
            .url(url)
            .method(Method::PUT)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 查询存量触发任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113274>
    pub async fn describe_inventory_trigger_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeInventoryTriggerJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("inventorytriggerjob/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 批量拉取存量触发任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/113275>
    pub async fn describe_inventory_trigger_jobs(
        &self,
        opt: Option<DescribeInventoryTriggerJobsOptions>,
    ) -> CosResult<CosResponse<DescribeInventoryTriggerJobsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let url = self.client.make_ci_url("inventorytriggerjob")?;
        let parts = RequestParts::from_options(opt.as_ref())?;
        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 图片审核
    // -----------------------------------------------------------------------

    /// 图片单次审核
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119478>
    ///
    /// 请求发往 COS Host：`GET /{ObjectKey}?ci-process=sensitive-content-recognition`。
    /// 仅使用 `detect_url` 时对象键可省略。
    pub async fn audit_image(
        &self,
        opt: AuditImageOptions,
    ) -> CosResult<CosResponse<AuditImageResult>> {
        opt.validate()?;

        let object_key = opt.object_key.as_deref().unwrap_or("").trim();
        let url = if object_key.is_empty() {
            self.client.bucket_url()?.clone()
        } else {
            self.client.make_bucket_url(object_key)?
        };
        let mut parts = RequestParts::from_options(Some(&opt))?;
        parts.insert_query("ci-process", "sensitive-content-recognition");

        let request = CosRequest::builder()
            .url(url)
            .method(Method::GET)
            .headers(parts.headers)
            .query(parts.query)
            .build();
        self.client.execute(request).await
    }

    /// 图片批量审核
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119479>
    pub async fn audit_images(
        &self,
        req: AuditImagesRequest,
    ) -> CosResult<CosResponse<AuditImagesResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("image/auditing")?;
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

    /// 查询图片审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119480>
    pub async fn describe_image_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeImageAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("image/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 反馈与预期不符的图片审核结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119481>
    ///
    /// 本接口不会直接改写审核结果。
    pub async fn report_image_auditing_bad_case(
        &self,
        req: ReportImageAuditingBadCaseRequest,
    ) -> CosResult<CosResponse<ReportImageAuditingBadCaseResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("report/badcase")?;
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

    // -----------------------------------------------------------------------
    // 视频审核
    // -----------------------------------------------------------------------

    /// 提交视频审核任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119485>
    ///
    /// 异步接口；提交后通过 [`describe_video_auditing_job`](Self::describe_video_auditing_job)
    /// 或回调获取结果。
    pub async fn create_video_auditing_job(
        &self,
        req: CreateVideoAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateVideoAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("video/auditing")?;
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

    /// 查询视频审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119486>
    ///
    /// `job_id` 支持逗号分隔传入多个任务 ID，最多 10 个。
    pub async fn describe_video_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeVideoAuditingJobResult>> {
        let job_id = job_id.into();
        validate_video_auditing_job_ids(&job_id)?;

        let url = self
            .client
            .make_ci_url(&format!("video/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 直播审核
    // -----------------------------------------------------------------------

    /// 提交直播审核任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121181>
    ///
    /// `POST /video/auditing`，`Type` 固定为 `live_video`。提交后通过
    /// [`describe_live_auditing_job`](Self::describe_live_auditing_job) 或回调获取结果；
    /// 可用 [`cancel_live_auditing_job`](Self::cancel_live_auditing_job) 取消进行中的任务。
    pub async fn create_live_auditing_job(
        &self,
        req: CreateLiveAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateLiveAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("video/auditing")?;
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

    /// 取消直播审核任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121182>
    pub async fn cancel_live_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<CancelLiveAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("video/cancel_auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::POST);
        self.client.execute(request).await
    }

    /// 查询直播审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121183>
    pub async fn describe_live_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeLiveAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("video/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 音频审核
    // -----------------------------------------------------------------------

    /// 提交音频审核任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119488>
    ///
    /// 异步接口；提交后通过 [`describe_audio_auditing_job`](Self::describe_audio_auditing_job)
    /// 或回调获取结果。
    pub async fn create_audio_auditing_job(
        &self,
        req: CreateAudioAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateAudioAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("audio/auditing")?;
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

    /// 查询音频审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/119489>
    pub async fn describe_audio_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeAudioAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("audio/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 文本审核
    // -----------------------------------------------------------------------

    /// 文本内容同步审核
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121170>
    ///
    /// `POST /text/auditing`，`Input.Content` 为 Base64 文本，结果同步返回。
    pub async fn audit_text(
        &self,
        req: AuditTextRequest,
    ) -> CosResult<CosResponse<AuditTextResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("text/auditing")?;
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

    /// 提交文本审核任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121171>
    ///
    /// 异步接口；审核 COS 对象或 URL，提交后通过
    /// [`describe_text_auditing_job`](Self::describe_text_auditing_job) 或回调获取结果。
    pub async fn create_text_auditing_job(
        &self,
        req: CreateTextAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateTextAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("text/auditing")?;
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

    /// 查询文本审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121172>
    pub async fn describe_text_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeTextAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("text/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    /// 反馈与预期不符的文本审核结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121173>
    ///
    /// 本接口不会直接改写审核结果。
    pub async fn report_text_auditing_bad_case(
        &self,
        req: ReportTextAuditingBadCaseRequest,
    ) -> CosResult<CosResponse<ReportTextAuditingBadCaseResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("report/badcase")?;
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

    // -----------------------------------------------------------------------
    // 文档审核
    // -----------------------------------------------------------------------

    /// 提交文档审核任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121175>
    ///
    /// 异步接口；审核 COS 对象或 URL，提交后通过
    /// [`describe_document_auditing_job`](Self::describe_document_auditing_job) 或回调获取结果。
    pub async fn create_document_auditing_job(
        &self,
        req: CreateDocumentAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateDocumentAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("document/auditing")?;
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

    /// 查询文档审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121176>
    pub async fn describe_document_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeDocumentAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("document/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }

    // -----------------------------------------------------------------------
    // 网页审核
    // -----------------------------------------------------------------------

    /// 提交网页审核任务
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121178>
    ///
    /// 异步接口；审核网页 URL，提交后通过
    /// [`describe_webpage_auditing_job`](Self::describe_webpage_auditing_job) 或回调获取结果。
    pub async fn create_webpage_auditing_job(
        &self,
        req: CreateWebpageAuditingJobRequest,
    ) -> CosResult<CosResponse<CreateWebpageAuditingJobResult>> {
        req.validate()?;

        let url = self.client.make_ci_url("webpage/auditing")?;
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

    /// 查询网页审核任务结果
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/121179>
    pub async fn describe_webpage_auditing_job(
        &self,
        job_id: impl Into<String>,
    ) -> CosResult<CosResponse<DescribeWebpageAuditingJobResult>> {
        let job_id = job_id.into();
        ensure_non_empty_str(&job_id, "job_id")?;

        let url = self
            .client
            .make_ci_url(&format!("webpage/auditing/{job_id}"))?;
        let request = self.client.simple_request(url, Method::GET);
        self.client.execute(request).await
    }
}
