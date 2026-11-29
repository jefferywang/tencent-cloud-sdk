use bon::Builder;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::FromHttpResponse;
use crate::ci::{CiAuditingListInfo, CiAuditingUserInfo};

/// 文本内容同步审核请求
///
/// `Input.Content` 为 Base64 文本，编码前原文不超过 10000 个 UTF-8 字符。
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct AuditTextRequest {
    /// 待审核文本
    #[serde(rename = "Input")]
    pub input: AuditTextInput,

    /// 审核规则；不填则使用默认策略
    #[serde(rename = "Conf", default, skip_serializing_if = "Option::is_none")]
    pub conf: Option<TextAuditingConf>,
}

/// 同步审核输入（纯文本）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct AuditTextInput {
    /// Base64 编码的文本内容（UTF-8）
    #[builder(into)]
    #[serde(rename = "Content")]
    pub content: String,

    /// 业务标识，最长 512 字节
    #[builder(into)]
    #[serde(rename = "DataId", default, skip_serializing_if = "Option::is_none")]
    pub data_id: Option<String>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default, skip_serializing_if = "Option::is_none")]
    pub user_info: Option<CiAuditingUserInfo>,
}

/// 提交文本审核任务请求（审核 COS 对象或 URL）
///
/// `object` 与 `url` 二选一。
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct CreateTextAuditingJobRequest {
    /// 待审核文本文件
    #[serde(rename = "Input")]
    pub input: TextAuditingInput,

    /// 审核规则；不填则使用默认策略
    #[serde(rename = "Conf", default, skip_serializing_if = "Option::is_none")]
    pub conf: Option<TextAuditingJobConf>,
}

/// 异步文本审核输入
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct TextAuditingInput {
    /// COS 对象键（UTF-8 / GBK，不超过 1MB）
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// 文本文件 URL
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// 业务标识，最长 512 字节
    #[builder(into)]
    #[serde(rename = "DataId", default, skip_serializing_if = "Option::is_none")]
    pub data_id: Option<String>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default, skip_serializing_if = "Option::is_none")]
    pub user_info: Option<CiAuditingUserInfo>,
}

/// 同步审核规则（无自动冻结）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct TextAuditingConf {
    /// 审核策略标识
    #[builder(into)]
    #[serde(rename = "BizType", default, skip_serializing_if = "Option::is_none")]
    pub biz_type: Option<String>,

    /// 使用 `Content` 时回调不生效
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,

    /// `Simple` / `Detail`，默认 `Simple`
    #[builder(into)]
    #[serde(
        rename = "CallbackVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调结构：`Simple` / `Detail`
    pub callback_version: Option<String>,

    /// `1` 全部片段，`2` 仅违规，默认 1
    #[serde(
        rename = "CallbackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调片段类型：`1` 全部，`2` 仅违规
    pub callback_type: Option<i32>,
}

/// 异步文本审核规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct TextAuditingJobConf {
    /// 审核策略标识
    #[builder(into)]
    #[serde(rename = "BizType", default, skip_serializing_if = "Option::is_none")]
    pub biz_type: Option<String>,

    /// 回调地址（`http://` 或 `https://`）
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "CallbackVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调结构：`Simple` / `Detail`
    pub callback_version: Option<String>,

    #[serde(
        rename = "CallbackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调片段类型：`1` 全部，`2` 仅违规
    pub callback_type: Option<i32>,

    /// 按分数自动冻结（仅 `Input.Object` 有效）
    #[serde(rename = "Freeze", default, skip_serializing_if = "Option::is_none")]
    pub freeze: Option<TextAuditingFreeze>,
}

/// 自动冻结阈值，取值 `[0, 100]`
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct TextAuditingFreeze {
    /// 色情分数阈值 `[0, 100]`，达到则自动冻结
    #[serde(rename = "PornScore", default, skip_serializing_if = "Option::is_none")]
    pub porn_score: Option<i32>,

    /// 广告分数阈值 `[0, 100]`，达到则自动冻结
    #[serde(rename = "AdsScore", default, skip_serializing_if = "Option::is_none")]
    pub ads_score: Option<i32>,

    #[serde(
        rename = "IllegalScore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 违法分数阈值 `[0, 100]`，达到则自动冻结
    pub illegal_score: Option<i32>,

    #[serde(
        rename = "AbuseScore",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 谩骂分数阈值 `[0, 100]`，达到则自动冻结
    pub abuse_score: Option<i32>,
}

/// 文本内容同步审核响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct AuditTextResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: TextAuditingJobDetail,
}

/// 提交文本审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateTextAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: TextAuditingJobAccepted,
}

/// 文本审核任务受理信息（异步提交回包）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextAuditingJobAccepted {
    /// 业务标识，提交时传入则原样返回
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// `Submitted` / `Success` / `Failed` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// COS 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,
}

/// 查询文本审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeTextAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: TextAuditingJobDetail,
}

/// 文本审核任务详情（同步结果、查询结果、详细回调共用）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextAuditingJobDetail {
    /// 错误码；仅失败时返回
    #[serde(rename = "Code", default)]
    pub code: Option<String>,

    /// 错误描述；仅失败时返回
    #[serde(rename = "Message", default)]
    pub message: Option<String>,

    /// 业务标识，提交时传入则原样返回
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// 同步：`Success` / `Failed`；异步另含 `Submitted` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// COS 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// Base64 文本；使用 `Content` 创建时返回
    #[serde(rename = "Content", default)]
    pub content: Option<String>,

    /// 上下文关联审核时返回的原文拼接
    #[serde(rename = "ContextText", default)]
    pub context_text: Option<String>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 文本分片数
    #[serde(rename = "SectionCount", default)]
    pub section_count: Option<i32>,

    /// 各场景置信度最高值
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<TextAuditingSummarySceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<TextAuditingSummarySceneInfo>,

    /// 违法场景审核结果
    #[serde(rename = "IllegalInfo", default)]
    pub illegal_info: Option<TextAuditingSummarySceneInfo>,

    /// 谩骂场景审核结果
    #[serde(rename = "AbuseInfo", default)]
    pub abuse_info: Option<TextAuditingSummarySceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<TextAuditingSummarySceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<TextAuditingSummarySceneInfo>,

    /// 分片/片段审核结果
    #[serde(rename = "Section", default)]
    pub section: Vec<TextAuditingSection>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default)]
    pub user_info: Option<CiAuditingUserInfo>,

    /// 账号黑白名单结果
    #[serde(rename = "ListInfo", default)]
    pub list_info: Option<CiAuditingListInfo>,

    /// `0` 未冻结，`1` 已冻结，`2` 已转移；同步接口固定为 0
    #[serde(rename = "ForbidState", default)]
    pub forbid_state: Option<i32>,
}

/// 任务级场景汇总
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextAuditingSummarySceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中该分类的分片数
    #[serde(rename = "Count", default)]
    pub count: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 文本分片审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextAuditingSection {
    /// 分片在原文中的起始位置（从 0 开始）
    #[serde(rename = "StartByte", default)]
    pub start_byte: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<TextAuditingSectionSceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<TextAuditingSectionSceneInfo>,

    /// 违法场景审核结果
    #[serde(rename = "IllegalInfo", default)]
    pub illegal_info: Option<TextAuditingSectionSceneInfo>,

    /// 谩骂场景审核结果
    #[serde(rename = "AbuseInfo", default)]
    pub abuse_info: Option<TextAuditingSectionSceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<TextAuditingSectionSceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<TextAuditingSectionSceneInfo>,
}

/// 分片级场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextAuditingSectionSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 命中关键词，多个以 `,` 分隔
    #[serde(rename = "Keywords", default)]
    pub keywords: Option<String>,

    /// 命中的子标签
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// 命中的敏感内容详情
    #[serde(rename = "HitInfos", default)]
    pub hit_infos: Vec<TextAuditingHitInfo>,

    /// 风险库命中详情
    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<TextAuditingLibResult>,
}

/// 命中的敏感内容详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextAuditingHitInfo {
    /// 命中的关键词
    #[serde(rename = "Keywords", default)]
    pub keywords: Option<String>,

    /// 命中的风险库名称
    #[serde(rename = "LibName", default)]
    pub lib_name: Option<String>,

    /// `Keyword` / `Model`
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,

    /// 关键词在原文中的位置
    #[serde(rename = "Positions", default)]
    pub positions: Vec<TextAuditingHitPosition>,
}

/// 关键词在原文中的位置
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextAuditingHitPosition {
    /// 起始位置
    #[serde(rename = "Start", default)]
    pub start: Option<String>,

    /// 结束位置
    #[serde(rename = "End", default)]
    pub end: Option<String>,
}

/// 文本风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct TextAuditingLibResult {
    /// `1` 预设风险库，`2` 自定义风险库
    #[serde(rename = "LibType", default)]
    pub lib_type: Option<i32>,

    /// 命中的风险库名称
    #[serde(rename = "LibName", default)]
    pub lib_name: Option<String>,

    /// 命中的关键词
    #[serde(rename = "Keywords", default)]
    pub keywords: Vec<String>,
}

/// 文本审核简洁回调（`X-Ci-Content-Version: Simple`，JSON）
///
/// - COS：<https://cloud.tencent.com/document/product/436/116557>
/// - CI：<https://cloud.tencent.com/document/product/460/62384>
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TextAuditingSimpleCallback {
    /// 错误码；仅失败时返回
    pub code: i32,

    /// 错误描述；仅失败时返回
    #[serde(default)]
    pub message: Option<String>,

    /// 回调数据
    #[serde(default)]
    pub data: Option<TextAuditingSimpleCallbackData>,
}

/// 简洁回调中的 `data`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TextAuditingSimpleCallbackData {
    /// 请求追踪 ID（异步任务多为 JobId）
    #[serde(default)]
    pub trace_id: Option<String>,

    /// 资源 URL
    #[serde(default)]
    pub url: Option<String>,

    /// 固定为 `ReviewText`
    #[serde(default)]
    pub event: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(default)]
    pub result: Option<i32>,

    /// 冻结状态；未设置自动冻结时多为 `0`
    #[serde(default)]
    pub forbidden_status: Option<i32>,

    /// 业务标识，提交时传入则原样返回
    #[serde(default)]
    pub data_id: Option<String>,

    /// 上传时设置的自定义 Header
    #[serde(default)]
    pub cos_headers: Option<BTreeMap<String, String>>,

    /// 涉黄场景审核结果
    #[serde(default)]
    pub porn_info: Option<TextAuditingSimpleSceneInfo>,

    /// 广告场景审核结果
    #[serde(default)]
    pub ads_info: Option<TextAuditingSimpleSceneInfo>,

    /// 谩骂场景审核结果
    #[serde(default)]
    pub abuse_info: Option<TextAuditingSimpleSceneInfo>,

    /// 违法场景审核结果
    #[serde(default)]
    pub illegal_info: Option<TextAuditingSimpleSceneInfo>,
}

/// 简洁回调中的单个场景
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TextAuditingSimpleSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(default)]
    pub hit_flag: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(default)]
    pub label: Option<String>,

    /// 命中该分类的数量
    #[serde(default)]
    pub count: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(default)]
    pub score: Option<i32>,
}

/// 文本审核详细回调（`X-Ci-Content-Version: Detail`，JSON）
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TextAuditingDetailCallback {
    /// 回调事件名
    #[serde(rename = "EventName", default)]
    pub event_name: String,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: TextAuditingDetailCallbackJob,
}

/// 详细回调中的任务详情
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TextAuditingDetailCallbackJob {
    /// 任务详情主体
    #[serde(flatten)]
    pub job: TextAuditingJobDetail,

    /// 存储桶名称
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,

    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,

    /// 上传时设置的自定义 Header
    #[serde(rename = "CosHeaders", default)]
    pub cos_headers: Option<BTreeMap<String, String>>,
}

/// 文本审核结果反馈请求（`ContentType` 固定为 `1`）
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct ReportTextAuditingBadCaseRequest {
    /// 数据类型。文本样本为 `1`
    #[serde(rename = "ContentType")]
    pub content_type: i32,

    /// Base64 文本样本。`ContentType = 1` 时必填
    #[builder(into)]
    #[serde(rename = "Text", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,

    /// 数据万象给出的标签，如 `Porn`
    #[builder(into)]
    #[serde(rename = "Label")]
    pub label: String,

    /// 期望的正确标签，如 `Normal`
    #[builder(into)]
    #[serde(rename = "SuggestedLabel")]
    pub suggested_label: String,

    /// 任务 ID
    #[builder(into)]
    #[serde(rename = "JobId", default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,

    /// 先前审核时间，如 `2021-08-07T12:12:12+08:00`
    #[builder(into)]
    #[serde(
        rename = "ModerationTime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub moderation_time: Option<String>,
}

/// 文本审核结果反馈响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct ReportTextAuditingBadCaseResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
}
