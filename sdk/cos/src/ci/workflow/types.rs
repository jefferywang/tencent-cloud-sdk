//! 媒体工作流请求 / 响应类型

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::super::{
    shared::{CiMediaOutput, CiResultInfo, ExtFilter, NotifyConfig},
    xml_map::XmlNameMap,
};
use crate::FromHttpResponse;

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
    #[serde(rename = "Name", default)]
    pub name: String,

    /// 状态：`Active` / `Paused`
    #[builder(into)]
    #[serde(rename = "State", default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,

    /// 拓扑
    #[serde(rename = "Topology", default)]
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
    #[serde(rename = "Type", default)]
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
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/113266>
/// - CI：<https://cloud.tencent.com/document/product/460/80039>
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
