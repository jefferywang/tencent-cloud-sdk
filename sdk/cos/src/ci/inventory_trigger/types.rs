//! 存量触发（Inventory Trigger）请求 / 响应类型

use super::super::shared::{CallBackMqConfig, CiMediaOutput, TimeInterval};
use crate::FromHttpResponse;
use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

/// 创建存量触发任务请求（`Type=Job` 或 `Type=Workflow`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateInventoryTriggerJobRequest {
    /// 任务名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,

    /// `Job` 或 `Workflow`
    #[builder(into)]
    #[serde(rename = "Type")]
    pub r#type: String,

    /// 输入
    #[serde(rename = "Input")]
    pub input: InventoryTriggerInput,

    /// 操作规则
    #[serde(rename = "Operation")]
    pub operation: InventoryTriggerOperation,
}

/// 存量触发输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct InventoryTriggerInput {
    /// COS 清单 manifest.json
    #[builder(into)]
    #[serde(rename = "Manifest", default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<String>,

    /// URL 列表文件
    #[builder(into)]
    #[serde(rename = "UrlFile", default, skip_serializing_if = "Option::is_none")]
    pub url_file: Option<String>,

    /// Object 前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 单个对象路径
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
}

/// 存量触发操作
///
/// - `Type=Job`：需填 [`tag`](Self::tag) / [`job_param`](Self::job_param) 等
/// - `Type=Workflow`：需填 [`workflow_ids`](Self::workflow_ids)
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct InventoryTriggerOperation {
    /// 时间过滤
    #[serde(
        rename = "TimeInterval",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 时间间隔（秒）
    pub time_interval: Option<TimeInterval>,

    /// 媒体任务 Tag（Job）
    #[builder(into)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,

    /// 输出（多数 Job Tag 必填）
    #[serde(rename = "Output", default, skip_serializing_if = "Option::is_none")]
    pub output: Option<CiMediaOutput>,

    /// 任务参数（Job）
    #[serde(rename = "JobParam", default, skip_serializing_if = "Option::is_none")]
    pub job_param: Option<InventoryTriggerJobParam>,
    /// 队列 ID

    #[builder(into)]
    #[serde(rename = "QueueId", default, skip_serializing_if = "Option::is_none")]
    pub queue_id: Option<String>,
    /// 队列类型

    #[builder(into)]
    #[serde(rename = "QueueType", default, skip_serializing_if = "Option::is_none")]
    pub queue_type: Option<String>,
    /// 用户数据

    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    /// 任务级别

    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    pub job_level: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调格式
    pub call_back_format: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调类型
    pub call_back_type: Option<String>,
    /// 回调地址

    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,

    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调消息队列配置
    pub call_back_mq_config: Option<CallBackMqConfig>,

    /// 工作流 ID（Workflow）
    #[builder(into)]
    #[serde(
        rename = "WorkflowIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 工作流 ID 列表
    pub workflow_ids: Option<String>,
}

/// 存量触发 Job 参数（优先 TemplateId）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct InventoryTriggerJobParam {
    #[builder(into)]
    #[serde(
        rename = "TemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 模板 ID
    pub template_id: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "TranscodeTemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 转码模板 ID
    pub transcode_template_id: Option<String>,
}

/// 创建存量触发任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateInventoryTriggerJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: InventoryTriggerJobDetail,
}

/// 存量触发任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct InventoryTriggerJobDetail {
    /// 错误码；仅失败时返回
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述；仅失败时返回
    #[serde(rename = "Message", default)]
    pub message: Option<String>,

    /// 类型
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,

    /// 识别出的实体名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// 任务状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间

    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间

    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,

    /// 待处理输入
    #[serde(rename = "Input", default)]
    pub input: Option<InventoryTriggerInput>,
    /// 操作

    #[serde(rename = "Operation", default)]
    pub operation: Option<InventoryTriggerOperation>,
}

/// 查询存量触发任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeInventoryTriggerJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: InventoryTriggerJobDetail,
    /// 不存在的任务 ID

    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 批量拉取存量触发任务选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeInventoryTriggerJobsOptions {
    /// 分页标记
    #[builder(into)]
    #[cos(query = "nextToken")]
    pub next_token: Option<String>,
    /// 大小

    #[cos(query = "size")]
    pub size: Option<i32>,

    /// `Workflow` / `Job`
    #[builder(into)]
    #[cos(query = "type")]
    pub r#type: Option<String>,
    /// 按时间排序：`Desc` / `Asc`

    #[builder(into)]
    #[cos(query = "orderByTime")]
    pub order_by_time: Option<String>,
    /// 状态过滤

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
    /// 工作流 ID

    #[builder(into)]
    #[cos(query = "workflowId")]
    pub workflow_id: Option<String>,

    /// 任务 ID
    #[builder(into)]
    #[cos(query = "jobId")]
    pub job_id: Option<String>,

    /// 识别出的实体名称
    #[builder(into)]
    #[cos(query = "name")]
    pub name: Option<String>,
}

/// 批量拉取存量触发任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeInventoryTriggerJobsResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<InventoryTriggerJobDetail>,
    /// 分页标记

    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}
