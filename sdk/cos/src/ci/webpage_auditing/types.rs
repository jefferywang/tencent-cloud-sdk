use bon::Builder;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::FromHttpResponse;
use crate::ci::{
    CiAuditingListInfo, CiAuditingLocation, CiAuditingObjectResult, CiAuditingUserInfo,
};

/// 提交网页审核任务请求
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct CreateWebpageAuditingJobRequest {
    /// 待审核网页
    #[serde(rename = "Input")]
    pub input: WebpageAuditingInput,

    /// 审核规则；不填则使用默认策略
    #[serde(rename = "Conf", default, skip_serializing_if = "Option::is_none")]
    pub conf: Option<WebpageAuditingConf>,
}

/// 待审核网页（仅支持 URL）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebpageAuditingInput {
    /// 网页链接
    #[builder(into)]
    #[serde(rename = "Url")]
    pub url: String,

    /// 业务标识，最长 512 字节，原样返回
    #[builder(into)]
    #[serde(rename = "DataId", default, skip_serializing_if = "Option::is_none")]
    pub data_id: Option<String>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default, skip_serializing_if = "Option::is_none")]
    pub user_info: Option<CiAuditingUserInfo>,
}

/// 网页审核规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebpageAuditingConf {
    /// 审核策略
    #[builder(into)]
    #[serde(rename = "BizType", default, skip_serializing_if = "Option::is_none")]
    pub biz_type: Option<String>,

    /// 审核场景（已不维护，请使用 `BizType`），如 `Porn,Ads`
    #[builder(into)]
    #[serde(
        rename = "DetectType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 审核场景类型（已不维护时请改用 `BizType`）
    pub detect_type: Option<String>,

    /// 回调地址（`http://` 或 `https://`）
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,

    /// 是否返回违规文本高亮 HTML，默认 `false`
    #[serde(
        rename = "ReturnHighlightHtml",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否返回违规文本高亮 HTML
    pub return_highlight_html: Option<bool>,
}

/// 提交网页审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateWebpageAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: WebpageAuditingJobAccepted,
}

/// 网页审核任务受理信息（提交任务回包）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingJobAccepted {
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

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,
}

/// 查询网页审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeWebpageAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: WebpageAuditingJobDetail,
}

/// 网页审核任务详情（查询结果 / 回调共用）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingJobDetail {
    /// 错误码；仅 `Failed` 时返回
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

    /// `Submitted` / `Success` / `Failed` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Suggestion", default)]
    pub suggestion: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// 送审的图片链接与文本段总数
    #[serde(rename = "PageCount", default)]
    pub page_count: Option<i32>,

    /// 各场景置信度最高值
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 各审核场景汇总结果
    #[serde(rename = "Labels", default)]
    pub labels: Option<WebpageAuditingLabels>,

    /// 网页内图片审核结果
    #[serde(rename = "ImageResults", default)]
    pub image_results: Option<WebpageAuditingImageResults>,

    /// 网页内文本审核结果
    #[serde(rename = "TextResults", default)]
    pub text_results: Option<WebpageAuditingTextResults>,

    /// 违规关键字高亮 HTML；请求指定 `ReturnHighlightHtml` 时返回
    #[serde(rename = "HighlightHtml", default)]
    pub highlight_html: Option<String>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default)]
    pub user_info: Option<CiAuditingUserInfo>,

    /// 账号黑白名单结果
    #[serde(rename = "ListInfo", default)]
    pub list_info: Option<CiAuditingListInfo>,

    /// `0` 未冻结，`1` 已冻结，`2` 已转移
    #[serde(rename = "ForbidState", default)]
    pub forbid_state: Option<i32>,
}

/// 任务级场景汇总（`Labels`）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingLabels {
    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<WebpageAuditingSummarySceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<WebpageAuditingSummarySceneInfo>,
}

/// 任务级场景汇总条目
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingSummarySceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 网页内图片审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingImageResults {
    /// 明细结果列表
    #[serde(rename = "Results", default)]
    pub results: Vec<WebpageAuditingImageResult>,
}

/// 单张网页图片审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingImageResult {
    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// OCR 文本；策略开启文本检测时返回
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Suggestion", default)]
    pub suggestion: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<WebpageAuditingImageSceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<WebpageAuditingImageSceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<WebpageAuditingImageSceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<WebpageAuditingImageSceneInfo>,
}

/// 图片场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingImageSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 命中的具体审核类别
    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    /// 命中的子标签
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// OCR 文本识别命中详情
    #[serde(rename = "OcrResults", default)]
    pub ocr_results: Vec<WebpageAuditingOcrResult>,

    /// 风险库命中详情
    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<WebpageAuditingImageLibResult>,

    /// 物体检测命中详情
    #[serde(rename = "ObjectResults", default)]
    pub object_results: Vec<CiAuditingObjectResult>,
}

/// OCR 命中片段
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingOcrResult {
    /// 识别出的文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 命中的关键词
    #[serde(rename = "Keywords", default)]
    pub keywords: Vec<String>,

    /// 检测框位置
    #[serde(rename = "Location", default)]
    pub location: Option<CiAuditingLocation>,
}

/// 图片风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingImageLibResult {
    /// 命中的风险库图片样本 ID
    #[serde(rename = "ImageId", default)]
    pub image_id: Option<String>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 网页内文本审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingTextResults {
    /// 明细结果列表
    #[serde(rename = "Results", default)]
    pub results: Vec<WebpageAuditingTextResult>,
}

/// 单段网页文本审核结果（约每 10000 UTF-8 字符一段）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingTextResult {
    /// 识别出的文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Suggestion", default)]
    pub suggestion: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<WebpageAuditingTextSceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<WebpageAuditingTextSceneInfo>,
}

/// 文本场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingTextSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 命中关键词，多个以 `,` 分隔
    #[serde(rename = "Keywords", default)]
    pub keywords: Option<String>,

    /// 风险库命中详情
    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<WebpageAuditingTextLibResult>,
}

/// 文本风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct WebpageAuditingTextLibResult {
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

/// 网页审核回调（JSON，`EventName` 为 `ReviewHtml`）
///
/// - COS：<https://cloud.tencent.com/document/product/436/116572>
/// - CI：<https://cloud.tencent.com/document/product/460/65808>
#[derive(Debug, Clone, Default, Deserialize)]
pub struct WebpageAuditingCallback {
    /// 回调事件名
    #[serde(rename = "EventName", default)]
    pub event_name: String,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: WebpageAuditingCallbackJob,
}

/// 回调中的任务详情
#[derive(Debug, Clone, Default, Deserialize)]
pub struct WebpageAuditingCallbackJob {
    /// 任务详情主体
    #[serde(flatten)]
    pub job: WebpageAuditingJobDetail,

    /// 存储桶名称
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,

    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,

    /// 上传时的自定义 Header；未设置则不返回
    #[serde(rename = "CosHeaders", default)]
    pub cos_headers: Option<BTreeMap<String, String>>,
}
