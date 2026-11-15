use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::{Manifest, Operation, ProgressSummary, Report};
use crate::FromHttpResponse;

// ---------------------------------------------------------------------------
// CreateJob
// ---------------------------------------------------------------------------

/// CreateJob 请求体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/38608>
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "CreateJobRequest")]
pub struct CreateJobRequest {
    /// 请求去重 token（1–64 字节，建议 UUID）
    #[builder(into)]
    #[serde(rename = "ClientRequestToken")]
    pub client_request_token: String,

    /// 执行前是否需确认，默认 false
    #[serde(
        rename = "ConfirmationRequired",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否需要确认
    pub confirmation_required: Option<bool>,

    /// 任务描述（0–256 字节）
    #[builder(into)]
    #[serde(
        rename = "Description",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 描述
    pub description: Option<String>,

    /// 对象清单
    #[serde(rename = "Manifest")]
    pub manifest: Manifest,

    /// 批量操作
    #[serde(rename = "Operation")]
    pub operation: Operation,

    /// 优先级（0–2147483647，越大越高）
    #[serde(rename = "Priority")]
    pub priority: i32,

    /// 完成报告
    #[serde(rename = "Report")]
    pub report: Report,

    /// 角色 ARN，如 `qcs::cam::uin/100000000001:roleName/COS_Batch_QcsRole`
    #[builder(into)]
    #[serde(rename = "RoleArn")]
    pub role_arn: String,
}

/// CreateJob 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "CreateJobResult")]
pub struct CreateJobResult {
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: String,
}

// ---------------------------------------------------------------------------
// DescribeJob
// ---------------------------------------------------------------------------

/// DescribeJob 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "DescribeJobResult")]
pub struct DescribeJobResult {
    /// 任务详情主体
    #[serde(rename = "Job", default)]
    pub job: Option<JobDetail>,
}

/// 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct JobDetail {
    /// 是否需要确认
    #[serde(rename = "ConfirmationRequired", default)]
    pub confirmation_required: Option<bool>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 描述

    #[serde(rename = "Description", default)]
    pub description: Option<String>,
    /// 失败原因列表

    #[serde(rename = "FailureReasons", default)]
    pub failure_reasons: Option<FailureReasons>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: String,
    /// 清单配置

    #[serde(rename = "Manifest", default)]
    pub manifest: Option<Manifest>,
    /// 操作

    #[serde(rename = "Operation", default)]
    pub operation: Option<Operation>,
    /// 优先级

    #[serde(rename = "Priority", default)]
    pub priority: i32,
    /// 进度摘要

    #[serde(rename = "ProgressSummary", default)]
    pub progress_summary: Option<ProgressSummary>,
    /// 报告配置

    #[serde(rename = "Report", default)]
    pub report: Option<Report>,
    /// 角色 ARN

    #[serde(rename = "RoleArn", default)]
    pub role_arn: Option<String>,
    /// 状态

    #[serde(rename = "Status", default)]
    pub status: Option<String>,
    /// 状态更新原因

    #[serde(rename = "StatusUpdateReason", default)]
    pub status_update_reason: Option<String>,
    /// 暂停原因

    #[serde(rename = "SuspendedCause", default)]
    pub suspended_cause: Option<String>,
    /// 暂停时间

    #[serde(rename = "SuspendedDate", default)]
    pub suspended_date: Option<String>,
    /// 终止时间

    #[serde(rename = "TerminationDate", default)]
    pub termination_date: Option<String>,
}

/// 失败原因列表
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FailureReasons {
    /// 任务失败列表
    #[serde(rename = "JobFailure", default)]
    pub job_failures: Vec<JobFailure>,
}

/// 单条失败原因
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct JobFailure {
    /// 失败错误码
    #[serde(rename = "FailureCode", default)]
    pub failure_code: String,
    /// 失败原因

    #[serde(rename = "FailureReason", default)]
    pub failure_reason: String,
}

// ---------------------------------------------------------------------------
// ListJobs
// ---------------------------------------------------------------------------

/// ListJobs 查询选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ListJobsOptions {
    /// 按状态过滤；不指定则返回全部
    #[builder(into)]
    #[cos(query = "jobStatuses")]
    pub job_statuses: Option<String>,

    /// 单次最大返回数（1–1000，默认 1000）
    #[cos(query = "maxResults")]
    pub max_results: Option<u32>,

    /// 分页标记（上一页返回的 NextToken / 最后一个 JobId）
    #[builder(into)]
    #[cos(query = "nextToken")]
    pub next_token: Option<String>,
}

/// ListJobs 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListJobsResult")]
pub struct ListJobsResult {
    /// 任务列表
    #[serde(rename = "Jobs", default)]
    pub jobs: Option<JobList>,
    /// 分页标记

    #[serde(rename = "NextToken", default)]
    pub next_token: Option<String>,
}

/// 任务列表容器
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct JobList {
    /// 成员列表
    #[serde(rename = "member", default)]
    pub members: Vec<JobListMember>,
}

/// ListJobs 中的任务摘要
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct JobListMember {
    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 描述

    #[serde(rename = "Description", default)]
    pub description: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: String,

    /// 操作类型字符串，如 `COSPutObjectCopy`
    #[serde(rename = "Operation", default)]
    pub operation: Option<String>,
    /// 优先级

    #[serde(rename = "Priority", default)]
    pub priority: i32,
    /// 进度摘要

    #[serde(rename = "ProgressSummary", default)]
    pub progress_summary: Option<ProgressSummary>,
    /// 状态

    #[serde(rename = "Status", default)]
    pub status: Option<String>,
    /// 终止时间

    #[serde(rename = "TerminationDate", default)]
    pub termination_date: Option<String>,
}

// ---------------------------------------------------------------------------
// UpdateJobPriority / UpdateJobStatus
// ---------------------------------------------------------------------------

/// UpdateJobPriority 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "UpdateJobPriorityResult")]
pub struct UpdateJobPriorityResult {
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: String,
    /// 优先级

    #[serde(rename = "Priority", default)]
    pub priority: i32,
}

/// UpdateJobStatus 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "UpdateJobStatusResult")]
pub struct UpdateJobStatusResult {
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: String,
    /// 状态

    #[serde(rename = "Status", default)]
    pub status: Option<String>,
    /// 状态更新原因

    #[serde(rename = "StatusUpdateReason", default)]
    pub status_update_reason: Option<String>,
}
