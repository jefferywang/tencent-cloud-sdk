//! 媒体工作流 API 类型
//!
//! 官方文档：
//! - 创建：<https://cloud.tencent.com/document/product/436/113261>
//! - 查询：<https://cloud.tencent.com/document/product/436/113262>
//! - 删除：<https://cloud.tencent.com/document/product/436/113263>
//! - 更新 / 启停：<https://cloud.tencent.com/document/product/436/113264>
//! - 测试触发：<https://cloud.tencent.com/document/product/436/113265>
//! - 回调内容：<https://cloud.tencent.com/document/product/436/113266>
//! - 实例详情：<https://cloud.tencent.com/document/product/436/113268>
//! - 实例列表：<https://cloud.tencent.com/document/product/436/113269>
//!
//! # 回调结构
//!
//! | 类型 | 说明 |
//! |------|------|
//! | [`MediaWorkflowCallback`] | 工作流执行完成回调（XML），含 [`WorkflowExecution`] |
//!
//! ```ignore
//! let cb: MediaWorkflowCallback = quick_xml::de::from_str(body)?;
//! ```

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;
use crate::{
    FromHttpResponse,
    CosRequest,
    CosResponse,
    CosResult,
    RequestParts,
    Validate,
    ensure_non_empty_str,
};
use super::{
    shared::{CiMediaOutput, CiResultInfo, ExtFilter, NotifyConfig},
    xml_map::XmlNameMap,
};
use http::Method;
use super::CiService;

/// 创建 / 更新工作流请求体
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaWorkflowRequest {
    /// 工作流定义
    #[serde(rename = "MediaWorkflow")]
    pub media_workflow: MediaWorkflow,
}

/// 媒体工作流
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWorkflow {
    /// 工作流名称（≤128）
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,

    /// 状态：`Active` / `Paused`
    #[builder(into)]
    #[serde(rename = "State", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,

    /// 拓扑
    #[serde(rename = "Topology")]
    pub topology: MediaWorkflowTopology,

    /// 工作流 ID（响应返回）
    #[builder(into)]
    #[serde(
        rename = "WorkflowId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 工作流 ID
    pub workflow_id: Option<String>,

    /// 创建时间（响应返回）
    #[builder(into)]
    #[serde(
        rename = "CreateTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 创建时间
    pub create_time: Option<String>,

    /// 更新时间（响应返回）
    #[builder(into)]
    #[serde(
        rename = "UpdateTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 更新时间
    pub update_time: Option<String>,
}

/// 工作流拓扑（Dependencies / Nodes 子元素名为动态节点 ID）
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct MediaWorkflowTopology {
    /// 节点依赖：节点名 → 下游节点名（逗号分隔）
    #[serde(rename = "Dependencies", default)]
    pub dependencies: XmlNameMap<String>,

    /// 节点定义：节点名 → 节点配置
    #[serde(rename = "Nodes", default)]
    pub nodes: XmlNameMap<MediaWorkflowNode>,
}

/// 工作流节点
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWorkflowNode {
    /// 节点类型（`Start` / `Transcode` / `Snapshot` / …）
    #[builder(into)]
    #[serde(rename = "Type")]
    pub r#type: String,

    /// 输入（`Start` 节点必填；部分处理节点可选）
    #[serde(rename = "Input", default, skip_serializing_if = "Option::is_none")]
    pub input: Option<MediaWorkflowNodeInput>,

    /// 操作规则（非 `Start` / `MediaInfo` / `FileInfo` 等节点）
    #[serde(rename = "Operation", default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<MediaWorkflowNodeOperation>,
}

/// 工作流节点输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWorkflowNodeInput {
    /// Object 前缀（Start 节点）
    #[builder(into)]
    #[serde(
        rename = "ObjectPrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub object_prefix: Option<String>,

    /// 回调配置
    #[serde(
        rename = "NotifyConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 通知配置
    pub notify_config: Option<NotifyConfig>,

    /// 后缀过滤
    #[serde(rename = "ExtFilter", default, skip_serializing_if = "Option::is_none")]
    pub ext_filter: Option<ExtFilter>,

    /// 倍速转码队列（Transcode 节点可选）
    #[builder(into)]
    #[serde(
        rename = "SpeedTranscodingQueueId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub speed_transcoding_queue_id: Option<String>,
}

/// 工作流节点操作（优先使用 [`template_id`](Self::template_id)）
///
/// 各任务类型的细粒度参数随具体提交任务接口扩展；此处覆盖拓扑中最常用的公共字段。
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWorkflowNodeOperation {
    /// 模板 ID
    #[builder(into)]
    #[serde(
        rename = "TemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 模板 ID
    pub template_id: Option<String>,

    /// 输出位置
    #[serde(rename = "Output", default, skip_serializing_if = "Option::is_none")]
    pub output: Option<CiMediaOutput>,

    /// 队列 ID
    #[builder(into)]
    #[serde(rename = "QueueId", default, skip_serializing_if = "Option::is_none")]
    pub queue_id: Option<String>,

    /// 转封装格式（Segment）
    #[builder(into)]
    #[serde(rename = "Format", default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,

    /// 转封装时长（Segment）
    #[builder(into)]
    #[serde(rename = "Duration", default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
}

/// 创建 / 更新工作流响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaWorkflowResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 媒体工作流

    #[serde(rename = "MediaWorkflow", default)]
    pub media_workflow: MediaWorkflow,
}

/// 查询工作流选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeMediaWorkflowsOptions {
    /// 工作流 ID，逗号分隔
    #[builder(into)]
    #[cos(query = "ids")]
    pub ids: Option<String>,

    /// 工作流名称
    #[builder(into)]
    #[cos(query = "name")]
    pub name: Option<String>,

    /// 页码，默认 1
    #[cos(query = "pageNumber")]
    pub page_number: Option<i32>,

    /// 每页个数，默认 10
    #[cos(query = "pageSize")]
    pub page_size: Option<i32>,
}

/// 查询工作流响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaWorkflowsResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 总数

    #[serde(rename = "TotalCount", default)]
    pub total_count: Option<i32>,

    /// 文档页码
    #[serde(rename = "PageNumber", default)]
    pub page_number: Option<i32>,
    /// 每页数量

    #[serde(rename = "PageSize", default)]
    pub page_size: Option<i32>,
    /// 媒体工作流列表

    #[serde(rename = "MediaWorkflowList", default)]
    pub media_workflow_list: Vec<MediaWorkflow>,

    /// 不存在的工作流 ID（逗号分隔字符串）
    #[serde(rename = "NonExistIDs", default)]
    pub non_exist_ids: Option<String>,
}

/// 删除工作流响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DeleteMediaWorkflowResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 工作流 ID

    #[serde(rename = "WorkflowId", default)]
    pub workflow_id: String,
}

/// 测试（触发）工作流选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct TriggerMediaWorkflowOptions {
    /// 工作流 ID
    #[builder(into)]
    #[cos(query = "workflowId")]
    pub workflow_id: String,

    /// 对象键（SDK 按 query 原样传递；如需编码请先自行处理）
    #[builder(into)]
    #[cos(query = "object")]
    pub object: String,

    /// 工作流名称
    #[builder(into)]
    #[cos(query = "name")]
    pub name: Option<String>,
}

/// 测试工作流响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct TriggerMediaWorkflowResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 工作流实例 ID
    #[serde(rename = "InstanceId", default)]
    pub instance_id: String,
}

/// 工作流回调内容（服务端推送，非客户端请求）
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/113266>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaWorkflowCallback {
    /// 回调事件名
    #[serde(rename = "EventName", default)]
    pub event_name: String,
    /// 工作流执行信息

    #[serde(rename = "WorkflowExecution", default)]
    pub workflow_execution: WorkflowExecution,
}

/// 工作流实例详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct WorkflowExecution {
    /// 工作流 ID
    #[serde(rename = "WorkflowId", default)]
    pub workflow_id: Option<String>,
    /// 工作流名称

    #[serde(rename = "WorkflowName", default)]
    pub workflow_name: Option<String>,
    /// 运行 ID

    #[serde(rename = "RunId", default)]
    pub run_id: Option<String>,

    /// 存储桶名称
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,

    /// COS 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
    /// 创建时间

    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,

    /// 任务状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 拓扑

    #[serde(rename = "Topology", default)]
    pub topology: Option<MediaWorkflowTopology>,

    /// 上传时设置的自定义 Header
    #[serde(rename = "CosHeaders", default)]
    pub cos_headers: Vec<WorkflowCosHeader>,
    /// 任务列表

    #[serde(rename = "Tasks", default)]
    pub tasks: Vec<WorkflowExecutionTask>,
}

/// 对象自定义 Header
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct WorkflowCosHeader {
    /// 键名
    #[serde(rename = "Key", default)]
    pub key: Option<String>,
    /// 值

    #[serde(rename = "Value", default)]
    pub value: Option<String>,
}

/// 工作流实例中的任务
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct WorkflowExecutionTask {
    /// 类型
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,
    /// 创建时间

    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 开始时间

    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间

    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,

    /// 任务状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// 识别出的实体名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 模板 ID

    #[serde(rename = "TemplateId", default)]
    pub template_id: Option<String>,
    /// 模板名

    #[serde(rename = "TemplateName", default)]
    pub template_name: Option<String>,

    /// 错误码；仅失败时返回
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述；仅失败时返回
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 结果信息

    #[serde(rename = "ResultInfo", default)]
    pub result_info: Option<CiResultInfo>,
}

/// 获取工作流实例详情响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaWorkflowExecutionResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 工作流执行信息

    #[serde(rename = "WorkflowExecution", default)]
    pub workflow_execution: WorkflowExecution,
}

/// 工作流实例列表查询选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeMediaWorkflowExecutionsOptions {
    /// 工作流 ID
    #[builder(into)]
    #[cos(query = "workflowId")]
    pub workflow_id: Option<String>,

    /// 识别出的实体名称
    #[builder(into)]
    #[cos(query = "name")]
    pub name: Option<String>,

    /// `Desc` / `Asc`，默认 `Desc`
    #[builder(into)]
    #[cos(query = "orderByTime")]
    pub order_by_time: Option<String>,

    /// 最大条数，默认 10，最大 100
    #[builder(into)]
    #[cos(query = "size")]
    pub size: Option<String>,

    /// 状态，逗号分隔
    #[builder(into)]
    #[cos(query = "states")]
    pub states: Option<String>,
    /// 创建时间起点

    #[builder(into)]
    #[cos(query = "startCreationTime")]
    pub start_creation_time: Option<String>,
    /// 创建时间终点

    #[builder(into)]
    #[cos(query = "endCreationTime")]
    pub end_creation_time: Option<String>,
    /// 分页标记

    #[builder(into)]
    #[cos(query = "nextToken")]
    pub next_token: Option<String>,

    /// 批量触发任务 ID
    #[builder(into)]
    #[cos(query = "jobId")]
    pub job_id: Option<String>,
}

/// 工作流实例列表项
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct WorkflowExecutionListItem {
    /// 运行 ID
    #[serde(rename = "RunId", default)]
    pub run_id: Option<String>,
    /// 工作流 ID

    #[serde(rename = "WorkflowId", default)]
    pub workflow_id: Option<String>,

    /// 任务状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 创建时间

    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,

    /// COS 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
}

/// 工作流实例列表响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaWorkflowExecutionsResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 分页标记

    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
    /// 工作流执行列表

    #[serde(rename = "WorkflowExecutionList", default)]
    pub workflow_execution_list: Vec<WorkflowExecutionListItem>,
}

impl<'a> CiService<'a> {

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

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    fn sample_topology() -> MediaWorkflowTopology {
        let mut dependencies = XmlNameMap::new();
        dependencies.insert("Start", "Transcode_1".into());
        dependencies.insert("Transcode_1", "End".into());

        let mut nodes = XmlNameMap::new();
        nodes.insert(
            "Start",
            MediaWorkflowNode::builder()
                .r#type("Start")
                .input(
                    MediaWorkflowNodeInput::builder()
                        .object_prefix("input/")
                        .build(),
                )
                .build(),
        );
        nodes.insert(
            "Transcode_1",
            MediaWorkflowNode::builder()
                .r#type("Transcode")
                .operation(
                    MediaWorkflowNodeOperation::builder()
                        .template_id("t1460606b9752148c4ab182f55163ba7cd")
                        .output(
                            CiMediaOutput::builder()
                                .region("ap-chongqing")
                                .bucket("test-1234567890")
                                .object("out/${RunId}/trans.{Ext}")
                                .build(),
                        )
                        .build(),
                )
                .build(),
        );

        MediaWorkflowTopology {
            dependencies,
            nodes,
        }
    }

    #[test]
    fn test_create_workflow_request_xml() -> Result<()> {
        let req = CreateMediaWorkflowRequest::builder()
            .media_workflow(
                MediaWorkflow::builder()
                    .name("workflow-1")
                    .state("Active")
                    .topology(sample_topology())
                    .build(),
            )
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Name>workflow-1</Name>"));
        assert!(xml.contains("<Start>Transcode_1</Start>"));
        assert!(xml.contains("<Type>Transcode</Type>"));
        assert!(xml.contains("<TemplateId>t1460606b9752148c4ab182f55163ba7cd</TemplateId>"));
        Ok(())
    }

    #[test]
    fn test_describe_workflows_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response>",
            "<RequestId>req-1</RequestId>",
            "<TotalCount>1</TotalCount>",
            "<PageNumber>1</PageNumber>",
            "<PageSize>10</PageSize>",
            "<MediaWorkflowList>",
            "<Name>workflow-1</Name>",
            "<WorkflowId>w123</WorkflowId>",
            "<State>Active</State>",
            "<Topology>",
            "<Dependencies><Start>End</Start></Dependencies>",
            "<Nodes><Start><Type>Start</Type>",
            "<Input><ObjectPrefix>input/</ObjectPrefix></Input>",
            "</Start></Nodes>",
            "</Topology>",
            "</MediaWorkflowList>",
            "<NonExistIDs>A,B</NonExistIDs>",
            "</Response>",
        );
        let resp: DescribeMediaWorkflowsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(resp.total_count, Some(1));
        assert_eq!(resp.media_workflow_list.len(), 1);
        assert_eq!(
            resp.media_workflow_list[0].workflow_id.as_deref(),
            Some("w123")
        );
        assert_eq!(resp.non_exist_ids.as_deref(), Some("A,B"));
        assert_eq!(
            resp.media_workflow_list[0]
                .topology
                .dependencies
                .get("Start")
                .map(String::as_str),
            Some("End")
        );
        Ok(())
    }

    #[test]
    fn test_trigger_and_execution_xml() -> Result<()> {
        let trigger: TriggerMediaWorkflowResult = quick_xml::de::from_str(
            "<Response><RequestId>r</RequestId><InstanceId>i123</InstanceId></Response>",
        )?;
        assert_eq!(trigger.instance_id, "i123");

        let list: DescribeMediaWorkflowExecutionsResult = quick_xml::de::from_str(concat!(
            "<Response><RequestId>r</RequestId><NextToken>n1</NextToken>",
            "<WorkflowExecutionList>",
            "<RunId>i1</RunId><WorkflowId>w1</WorkflowId><State>Success</State>",
            "<Object>a.mp4</Object>",
            "</WorkflowExecutionList></Response>",
        ))?;
        assert_eq!(list.next_token.as_deref(), Some("n1"));
        assert_eq!(
            list.workflow_execution_list[0].run_id.as_deref(),
            Some("i1")
        );
        Ok(())
    }

    #[test]
    fn test_workflow_callback_xml() -> Result<()> {
        let xml = concat!(
            "<Response><EventName>WorkflowFinish</EventName>",
            "<WorkflowExecution><RunId>i1</RunId><State>Success</State>",
            "<Tasks><Type>Transcode</Type><State>Success</State>",
            "<JobId>j1</JobId><Name>Transcode_1</Name>",
            "<ResultInfo><ObjectCount>1</ObjectCount>",
            "<ObjectInfo><ObjectName>out.mp4</ObjectName></ObjectInfo>",
            "</ResultInfo></Tasks>",
            "</WorkflowExecution></Response>",
        );
        let cb: MediaWorkflowCallback = quick_xml::de::from_str(xml)?;
        assert_eq!(cb.event_name, "WorkflowFinish");
        assert_eq!(cb.workflow_execution.tasks.len(), 1);
        assert_eq!(
            cb.workflow_execution.tasks[0]
                .result_info
                .as_ref()
                .and_then(|r| r.object_info.first())
                .and_then(|o| o.object_name.as_deref()),
            Some("out.mp4")
        );
        Ok(())
    }
}
