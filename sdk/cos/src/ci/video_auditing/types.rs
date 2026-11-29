use bon::Builder;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::FromHttpResponse;
use crate::ci::{
    CiAuditingListInfo, CiAuditingLocation, CiAuditingObjectResult, CiAuditingUserInfo,
};

/// 提交视频审核任务请求
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct CreateVideoAuditingJobRequest {
    /// 待审核视频
    #[serde(rename = "Input")]
    pub input: VideoAuditingInput,

    /// 审核规则；须包含截帧配置
    #[serde(rename = "Conf")]
    pub conf: VideoAuditingConf,
}

/// 待审核视频
///
/// `object` 与 `url` 二选一。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct VideoAuditingInput {
    /// COS 对象键
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// 视频 URL
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// 业务标识，最长 512 字节，原样返回
    #[builder(into)]
    #[serde(rename = "DataId", default, skip_serializing_if = "Option::is_none")]
    pub data_id: Option<String>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default, skip_serializing_if = "Option::is_none")]
    pub user_info: Option<CiAuditingUserInfo>,
}

/// 视频审核规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct VideoAuditingConf {
    /// 审核策略
    #[builder(into)]
    #[serde(rename = "BizType", default, skip_serializing_if = "Option::is_none")]
    pub biz_type: Option<String>,

    /// 视频截帧配置
    #[serde(rename = "Snapshot")]
    pub snapshot: VideoAuditingSnapshot,

    /// 回调地址（`http://` 或 `https://`）
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,

    /// 回调结构：`Simple` / `Detail`，默认 `Simple`
    #[builder(into)]
    #[serde(
        rename = "CallbackVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调结构：`Simple` / `Detail`
    pub callback_version: Option<String>,

    /// `0` 只审画面，`1` 同时审声音，默认 0
    #[serde(
        rename = "DetectContent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否同时审核声音等扩展内容
    pub detect_content: Option<i32>,

    /// 回调片段：`1` 全部，`2` 仅违规，默认 1
    #[serde(
        rename = "CallbackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调片段类型：`1` 全部，`2` 仅违规
    pub callback_type: Option<i32>,

    /// 按分数自动冻结
    #[serde(rename = "Freeze", default, skip_serializing_if = "Option::is_none")]
    pub freeze: Option<VideoAuditingFreeze>,
}

/// 视频截帧配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct VideoAuditingSnapshot {
    /// `Interval` / `Average` / `Fps`，默认 `Interval`
    #[builder(into)]
    #[serde(rename = "Mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,

    /// 截帧数量，范围 `(0, 10000]`
    #[serde(rename = "Count")]
    pub count: i32,

    /// 截帧频率，范围 `(0, 60]`，单位秒
    #[serde(
        rename = "TimeInterval",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 时间间隔（秒）
    pub time_interval: Option<f64>,
}

/// 自动冻结阈值，取值 `[0, 100]`
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct VideoAuditingFreeze {
    /// 色情分数阈值 `[0, 100]`，达到则自动冻结
    #[serde(rename = "PornScore", default, skip_serializing_if = "Option::is_none")]
    pub porn_score: Option<i32>,

    /// 广告分数阈值 `[0, 100]`，达到则自动冻结
    #[serde(rename = "AdsScore", default, skip_serializing_if = "Option::is_none")]
    pub ads_score: Option<i32>,
}

/// 提交视频审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateVideoAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: VideoAuditingJobAccepted,
}

/// 视频审核任务受理信息（提交任务回包）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingJobAccepted {
    /// 业务标识，提交时传入则原样返回
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// `Submitted` / `Snapshoting` / `Success` / `Failed` / `Auditing`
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

    /// 业务用户信息
    #[serde(rename = "UserInfo", default)]
    pub user_info: Option<CiAuditingUserInfo>,
}

/// 查询视频审核任务响应
///
/// `jobId` 可传多个（逗号分隔，最多 10 个），因此 `JobsDetail` 为数组。
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeVideoAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<VideoAuditingJobDetail>,
}

/// 视频审核任务详情（查询结果 / 详细回调共用结论字段）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingJobDetail {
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

    /// `Submitted` / `Snapshoting` / `Success` / `Failed` / `Auditing`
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

    /// 截图总数量
    #[serde(rename = "SnapshotCount", default)]
    pub snapshot_count: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 各场景置信度的最高值
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<VideoAuditingSummarySceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<VideoAuditingSummarySceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<VideoAuditingSummarySceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<VideoAuditingSummarySceneInfo>,

    /// 截图审核结果
    #[serde(rename = "Snapshot", default)]
    pub snapshot: Vec<VideoAuditingSnapshotResult>,

    /// 音频片段审核结果
    #[serde(rename = "AudioSection", default)]
    pub audio_section: Vec<VideoAuditingAudioSection>,

    /// 业务用户信息
    #[serde(rename = "UserInfo", default)]
    pub user_info: Option<CiAuditingUserInfo>,

    /// 账号黑白名单结果
    #[serde(rename = "ListInfo", default)]
    pub list_info: Option<CiAuditingListInfo>,

    /// `0` 未冻结，`1` 已冻结，`2` 已转移
    #[serde(rename = "ForbidState", default)]
    pub forbid_state: Option<i32>,

    /// 审核类型；直播流审核为 `live_video`（详细回调）
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,
}

/// 任务级场景汇总（命中截图张数）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingSummarySceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中该分类的截图张数
    #[serde(rename = "Count", default)]
    pub count: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 单帧截图审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingSnapshotResult {
    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 截图位于视频中的时间，单位毫秒
    #[serde(rename = "SnapshotTime", default)]
    pub snapshot_time: Option<i64>,

    /// 识别出的文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// 命中的子标签
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<VideoAuditingFrameSceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<VideoAuditingFrameSceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<VideoAuditingFrameSceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<VideoAuditingFrameSceneInfo>,
}

/// 截图场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingFrameSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// 命中的具体审核类别
    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    /// 命中的子标签
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// OCR 文本识别命中详情
    #[serde(rename = "OcrResults", default)]
    pub ocr_results: Vec<VideoAuditingOcrResult>,

    /// 风险库命中详情
    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<VideoAuditingImageLibResult>,

    /// 物体检测命中；详细回调可能返回
    #[serde(rename = "ObjectResults", default)]
    pub object_results: Vec<CiAuditingObjectResult>,
}

/// OCR 命中片段
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingOcrResult {
    /// 识别出的文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 命中的关键词
    #[serde(rename = "Keywords", default)]
    pub keywords: Vec<String>,

    /// 命中的子标签
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// 检测框位置
    #[serde(rename = "Location", default)]
    pub location: Option<CiAuditingLocation>,
}

/// 截图风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingImageLibResult {
    /// 命中的风险库图片样本 ID
    #[serde(rename = "ImageId", default)]
    pub image_id: Option<String>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 音频片段审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingAudioSection {
    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 识别出的文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 片段起始时间，单位毫秒
    #[serde(rename = "OffsetTime", default)]
    pub offset_time: Option<i64>,

    /// 片段时长，单位毫秒
    #[serde(rename = "Duration", default)]
    pub duration: Option<i64>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// 命中的子标签
    #[serde(rename = "SubLabel", default)]
    pub sub_label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<VideoAuditingAudioSceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<VideoAuditingAudioSceneInfo>,
}

/// 音频场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingAudioSceneInfo {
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

    /// 命中的关键词
    #[serde(rename = "Keywords", default)]
    pub keywords: Vec<String>,

    /// 风险库命中详情
    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<VideoAuditingTextLibResult>,
}

/// 音频文本风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VideoAuditingTextLibResult {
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

/// 视频审核简洁回调（`X-Ci-Content-Version: Simple`，JSON）
///
/// - COS：<https://cloud.tencent.com/document/product/436/116553>
/// - CI：<https://cloud.tencent.com/document/product/460/60766>
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VideoAuditingSimpleCallback {
    /// 错误码；仅失败时返回
    pub code: i32,

    /// 错误描述；仅失败时返回
    #[serde(default)]
    pub message: Option<String>,

    /// 回调数据
    #[serde(default)]
    pub data: Option<VideoAuditingSimpleCallbackData>,
}

/// 简洁回调中的 `data`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VideoAuditingSimpleCallbackData {
    /// 请求追踪 ID（异步任务多为 JobId）
    #[serde(default)]
    pub trace_id: Option<String>,

    /// 资源 URL
    #[serde(default)]
    pub url: Option<String>,

    /// 固定为 `ReviewVideo`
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
    pub porn_info: Option<VideoAuditingSimpleSceneInfo>,

    /// 广告场景审核结果
    #[serde(default)]
    pub ads_info: Option<VideoAuditingSimpleSceneInfo>,
}

/// 简洁回调中的单个场景
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VideoAuditingSimpleSceneInfo {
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

/// 视频审核详细回调（`X-Ci-Content-Version: Detail`，JSON）
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VideoAuditingDetailCallback {
    /// 回调事件名
    #[serde(rename = "EventName", default)]
    pub event_name: String,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: VideoAuditingDetailCallbackJob,
}

/// 详细回调中的任务详情
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VideoAuditingDetailCallbackJob {
    /// 任务详情主体
    #[serde(flatten)]
    pub job: VideoAuditingJobDetail,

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
