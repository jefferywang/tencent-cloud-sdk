//! 批量处理（Batch）公共元素与请求/响应类型
//!
//! 官方文档：
//! - 公共元素：<https://cloud.tencent.com/document/product/436/38607>
//! - CreateJob：<https://cloud.tencent.com/document/product/436/38608>
//! - DescribeJob：<https://cloud.tencent.com/document/product/436/38609>
//! - ListJobs：<https://cloud.tencent.com/document/product/436/38611>
//! - UpdateJobPriority：<https://cloud.tencent.com/document/product/436/38612>
//! - UpdateJobStatus：<https://cloud.tencent.com/document/product/436/38613>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

// ---------------------------------------------------------------------------
// Manifest
// ---------------------------------------------------------------------------

/// 待处理对象清单
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Manifest {
    /// 清单文件位置
    #[serde(rename = "Location")]
    pub location: ManifestLocation,

    /// 清单格式说明
    #[serde(rename = "Spec")]
    pub spec: ManifestSpec,
}

/// 清单文件位置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ManifestLocation {
    /// 清单对象 ETag（1–1024 字节）
    #[builder(into)]
    #[serde(rename = "ETag")]
    pub etag: String,

    /// 清单对象 ARN（1–1024 字节）
    #[builder(into)]
    #[serde(rename = "ObjectArn")]
    pub object_arn: String,

    /// 清单对象版本 ID
    #[builder(into)]
    #[serde(
        rename = "ObjectVersionId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub object_version_id: Option<String>,
}

/// 清单格式
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct ManifestSpec {
    /// 格式：`COSBatchOperations_CSV_V1` 或 `COSInventoryReport_CSV_V1`
    #[builder(into)]
    #[serde(rename = "Format")]
    pub format: String,

    /// CSV 字段列表（Format 为 `COSBatchOperations_CSV_V1` 时使用）
    ///
    /// 合法值：`Ignore`、`Bucket`、`Key`、`VersionId`
    #[serde(rename = "Fields", default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<ManifestFields>,
}

/// 清单字段列表（`<Fields><member>...</member></Fields>`）
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ManifestFields {
    /// 字段成员列表
    #[serde(rename = "member", default)]
    pub member: Vec<String>,
}

impl ManifestFields {
    /// 由字段名列表构造
    pub fn from_members(members: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            member: members.into_iter().map(Into::into).collect(),
        }
    }
}

// ---------------------------------------------------------------------------
// Operation
// ---------------------------------------------------------------------------

/// 批量操作（单个任务只能包含其中一种）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Operation {
    /// 批量复制
    #[serde(
        rename = "COSPutObjectCopy",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub put_object_copy: Option<CosPutObjectCopy>,

    /// 批量恢复归档
    #[serde(
        rename = "COSInitiateRestoreObject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub initiate_restore_object: Option<CosInitiateRestoreObject>,

    /// 批量删除（空节点即可，指定即表示删除）
    #[serde(
        rename = "COSDeleteObject",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub delete_object: Option<CosDeleteObject>,

    /// 批量打标签
    #[serde(
        rename = "COSPutObjectTagging",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub put_object_tagging: Option<CosPutObjectTagging>,
}

impl Operation {
    /// 批量复制操作
    pub fn put_object_copy(copy: CosPutObjectCopy) -> Self {
        Self {
            put_object_copy: Some(copy),
            ..Default::default()
        }
    }

    /// 批量恢复归档操作
    pub fn initiate_restore_object(restore: CosInitiateRestoreObject) -> Self {
        Self {
            initiate_restore_object: Some(restore),
            ..Default::default()
        }
    }

    /// 批量删除操作
    pub fn delete_object() -> Self {
        Self {
            delete_object: Some(CosDeleteObject {}),
            ..Default::default()
        }
    }

    /// 批量打标签操作
    pub fn put_object_tagging(tagging: CosPutObjectTagging) -> Self {
        Self {
            put_object_tagging: Some(tagging),
            ..Default::default()
        }
    }
}

/// 批量复制参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosPutObjectCopy {
    /// ACL 复制方式：`Copy` / `Replaced` / `Add`
    ///
    /// * `Copy`：继承源对象ACL。
    /// * `Replaced`：替换源 ACL。
    /// * `Add`：在源 ACL 的基础上添加新的 ACL。
    #[builder(into)]
    #[serde(
        rename = "AccessControlDirective",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub access_control_directive: Option<String>,

    /// 控制对象的具体访问权限
    #[serde(
        rename = "AccessControlGrants",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub access_control_grants: Option<AccessControlGrants>,

    /// 定义对象的 ACL 属性。有效值：`private` / `public-read`
    #[builder(into)]
    #[serde(
        rename = "CannedAccessControlList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub canned_access_control_list: Option<String>,

    /// 是否替换源对象前缀
    #[serde(
        rename = "PrefixReplace",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prefix_replace: Option<bool>,

    /// 待替换的源前缀
    #[builder(into)]
    #[serde(
        rename = "ResourcesPrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub resources_prefix: Option<String>,

    /// 替换后的目标前缀
    #[builder(into)]
    #[serde(
        rename = "TargetKeyPrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub target_key_prefix: Option<String>,

    /// 对象在该时间后被修改才执行
    #[builder(into)]
    #[serde(
        rename = "ModifiedSinceConstraint",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub modified_since_constraint: Option<String>,

    /// 对象在该时间后未被修改才执行
    #[builder(into)]
    #[serde(
        rename = "UnModifiedSinceConstraint",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub unmodified_since_constraint: Option<String>,

    /// 元数据复制方式：`Copy` / `Replaced` / `Add`
    ///
    /// * `Copy`：继承源对象元数据。
    /// * `Replaced`：替换源元数据。
    /// * `Add`：在源元数据的基础上添加新的元数据。
    #[builder(into)]
    #[serde(
        rename = "MetadataDirective",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_directive: Option<String>,

    /// 新元数据
    #[serde(
        rename = "NewObjectMetadata",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub new_object_metadata: Option<NewObjectMetadata>,

    /// 标签复制方式：`Copy` / `Replaced` / `Add`
    ///
    /// * `Copy`：继承源对象标签。
    /// * `Replaced`：替换源标签。
    /// * `Add`：在源标签的基础上添加新的标签。
    #[builder(into)]
    #[serde(
        rename = "TaggingDirective",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tagging_directive: Option<String>,

    /// 新标签
    #[serde(
        rename = "NewObjectTagging",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub new_object_tagging: Option<NewObjectTagging>,

    /// 存储类型，如 `STANDARD`、`STANDARD_IA`。默认值为 `STANDARD`。
    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 存储类型
    pub storage_class: Option<String>,

    /// 目标存储桶 ARN（必填），如
    /// `qcs::cos:ap-chengdu:uid/1250000000:examplebucket-1250000000`
    #[builder(into)]
    #[serde(rename = "TargetResource")]
    pub target_resource: String,
}

/// 批量恢复归档参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosInitiateRestoreObject {
    /// 副本过期天数（1–365）
    #[serde(rename = "ExpirationInDays")]
    pub expiration_in_days: i32,

    /// 恢复模式：`Bulk` / `Standard`
    #[builder(into)]
    #[serde(rename = "JobTier")]
    pub job_tier: String,
}

/// 批量删除标记（空节点）
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CosDeleteObject {}

/// 批量打标签参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosPutObjectTagging {
    /// 标签处理方式：`Replaced` / `Add`
    ///
    /// * `Replaced`：替换源标签。
    /// * `Add`：在源标签的基础上添加新的标签。
    #[builder(into)]
    #[serde(
        rename = "TaggingDirective",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tagging_directive: Option<String>,

    /// 标签集合
    #[serde(rename = "TagSet", default, skip_serializing_if = "Option::is_none")]
    pub tag_set: Option<NewObjectTagging>,
}

/// 对象标签集合（批量处理用，标签节点为 `COSTag`）
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NewObjectTagging {
    /// 标签列表
    #[serde(rename = "COSTag", default)]
    pub tags: Vec<CosTag>,
}

impl NewObjectTagging {
    /// 由标签列表构造
    pub fn from_tags(tags: impl IntoIterator<Item = CosTag>) -> Self {
        Self {
            tags: tags.into_iter().collect(),
        }
    }
}

/// 批量处理标签项
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

impl CosTag {
    /// 构造标签
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

/// ACL 授权列表
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccessControlGrants {
    /// 授权列表
    #[serde(rename = "COSGrant", default)]
    pub grants: Vec<CosGrant>,
}

/// 单项 ACL 授权
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosGrant {
    /// 被授权者
    #[serde(rename = "Grantee")]
    pub grantee: BatchGrantee,

    /// `READ` / `WRITE` / `FULL_CONTROL`
    #[builder(into)]
    #[serde(rename = "Permission")]
    pub permission: String,
}

/// 批量处理被授权者
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct BatchGrantee {
    #[builder(into)]
    #[serde(
        rename = "DisplayName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 显示名称
    pub display_name: Option<String>,

    /// qcs 用户 ID，如 `qcs::cam::uin/100000000001:uin/100000000001`
    #[builder(into)]
    #[serde(rename = "Identifier")]
    pub identifier: String,

    /// 目前仅支持 `ID`
    #[builder(into)]
    #[serde(rename = "TypeIdentifier")]
    pub type_identifier: String,
}

/// 新对象元数据
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct NewObjectMetadata {
    #[builder(into)]
    #[serde(
        rename = "CacheControl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// Cache-Control
    pub cache_control: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "ContentDisposition",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// Content-Disposition
    pub content_disposition: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "ContentEncoding",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// Content-Encoding
    pub content_encoding: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "ContentType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否按 Content-Type 过滤
    pub content_type: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "HttpExpiresDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// Expires 时间
    pub http_expires_date: Option<String>,

    /// 服务端加密算法，目前仅支持 `AES256`
    #[builder(into)]
    #[serde(
        rename = "SSEAlgorithm",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sse_algorithm: Option<String>,

    /// 用户自定义元数据
    #[serde(
        rename = "UserMetadata",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_metadata: Option<UserMetadataList>,
}

/// 用户自定义元数据列表
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserMetadataList {
    /// 字段成员列表
    #[serde(rename = "member", default)]
    pub member: Vec<MetadataEntry>,
}

/// 元数据键值对
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MetadataEntry {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

// ---------------------------------------------------------------------------
// Report / ProgressSummary
// ---------------------------------------------------------------------------

/// 任务完成报告配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Report {
    /// 报告投递存储桶 ARN
    #[builder(into)]
    #[serde(rename = "Bucket")]
    pub bucket: String,

    /// 是否输出报告
    #[serde(rename = "Enabled")]
    pub enabled: bool,

    /// 报告格式，合法值：`Report_CSV_V1`
    #[builder(into)]
    #[serde(rename = "Format")]
    pub format: String,

    /// 报告前缀（0–256 字节）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 报告范围：`AllTasks` / `FailedTasksOnly`
    #[builder(into)]
    #[serde(rename = "ReportScope")]
    pub report_scope: String,
}

/// 任务执行进度摘要
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ProgressSummary {
    /// 失败任务数
    #[serde(rename = "NumberOfTasksFailed", default)]
    pub number_of_tasks_failed: i64,
    /// 成功任务数

    #[serde(rename = "NumberOfTasksSucceeded", default)]
    pub number_of_tasks_succeeded: i64,
    /// 任务总数

    #[serde(rename = "TotalNumberOfTasks", default)]
    pub total_number_of_tasks: i64,

    /// 自动生成清单状态：`Finished` / `Failed` / `Working`
    #[serde(
        rename = "AutoManifestStatus",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_manifest_status: Option<String>,
}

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
