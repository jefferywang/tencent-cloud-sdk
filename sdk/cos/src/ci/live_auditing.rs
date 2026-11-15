//! 直播流审核 API 类型
//!
//! 官方文档：
//! - 提交任务：<https://cloud.tencent.com/document/product/436/121181>
//! - 取消任务：<https://cloud.tencent.com/document/product/436/121182>
//! - 查询任务：<https://cloud.tencent.com/document/product/436/121183>
//! - 回调内容：<https://cloud.tencent.com/document/product/436/116574>
//!
//! 提交/查询路径与点播视频审核相同（`/video/auditing`），通过 `Type = live_video` 区分。
//!
//! # 回调结构
//!
//! 与点播视频相同，通过回调内容版本区分（`X-Ci-Content-Version: Simple|Detail`）；
//! 详细回调中 `Type` 为 `live_video`，`EventName` / `event` 仍为 `ReviewVideo`。
//!
//! | 形态 | 类型 | 说明 |
//! |------|------|------|
//! | Simple | [`LiveAuditingSimpleCallback`] → [`LiveAuditingSimpleCallbackData`] | 简洁 JSON |
//! | Detail | [`LiveAuditingDetailCallback`] → [`LiveAuditingDetailCallbackJob`] | 详细 JSON，内含 [`LiveAuditingJobDetail`] |
//!
//! ```ignore
//! let cb: LiveAuditingDetailCallback = serde_json::from_slice(body)?;
//! ```

use std::collections::BTreeMap;
use bon::Builder;
use serde::{Deserialize, Serialize};
use crate::{
    FromHttpResponse,
    CosRequest,
    CosResponse,
    CosResult,
    RequestParts,
    Validate,
    ensure_non_empty_str,
};
use super::{CiAuditingListInfo, CiAuditingLocation, CiAuditingObjectResult, CiAuditingUserInfo};
use http::Method;
use super::CiService;

/// 提交直播审核任务请求
///
/// `Type` 固定为 `live_video`；`Conf.BizType` 必填。
#[derive(Debug, Clone, Default, Builder, Serialize)]
#[serde(rename = "Request")]
pub struct CreateLiveAuditingJobRequest {
    /// 审核任务类型，直播流固定为 `live_video`
    #[builder(into, default = "live_video".to_string())]
    #[serde(rename = "Type")]
    pub r#type: String,

    /// 待审核直播流
    #[serde(rename = "Input")]
    pub input: LiveAuditingInput,

    /// 审核规则（须包含 `BizType`）
    #[serde(rename = "Conf")]
    pub conf: LiveAuditingConf,

    /// 直播流转存配置
    #[serde(
        rename = "StorageConf",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 直播流转存配置
    pub storage_conf: Option<LiveAuditingStorageConf>,
}

/// 待审核直播流
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LiveAuditingInput {
    /// 直播流播放地址，如 `rtmp://example.com/live/123`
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

/// 直播审核规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LiveAuditingConf {
    /// 审核策略（必填）
    #[builder(into)]
    #[serde(rename = "BizType")]
    pub biz_type: String,

    /// 回调地址（`http://` 或 `https://`）
    #[builder(into)]
    #[serde(rename = "Callback", default, skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,

    /// 回调片段：`1` 全部截帧/音频，`2` 仅违规，默认 1
    #[serde(
        rename = "CallbackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调片段类型：`1` 全部，`2` 仅违规
    pub callback_type: Option<i32>,
}

/// 直播流转存配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LiveAuditingStorageConf {
    /// 转存路径；m3u8 为 `Path/{$JobId}.m3u8`，ts 为 `Path/{$JobId}-{$Realtime}.ts`
    #[builder(into)]
    #[serde(rename = "Path", default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// 提交直播审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateLiveAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: LiveAuditingJobAccepted,
}

/// 直播审核任务受理信息（提交任务回包）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingJobAccepted {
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

    /// 固定为 `live_video`
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,
}

/// 取消直播审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CancelLiveAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: LiveAuditingJobCancelled,
}

/// 已取消的直播审核任务信息
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingJobCancelled {
    /// 业务标识，提交时传入则原样返回
    #[serde(rename = "DataId", default)]
    pub data_id: Option<String>,

    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// 任务状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
}

/// 查询直播审核任务响应
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeLiveAuditingJobResult {
    /// 每次请求的服务端 RequestId，排障时使用
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: LiveAuditingJobDetail,
}

/// 直播审核任务详情（查询结果 / 详细回调共用）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingJobDetail {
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

    /// `Submitted` / `Snapshotting` / `Success` / `Failed` / `Auditing`
    #[serde(rename = "State", default)]
    pub state: Option<String>,

    /// 任务创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,

    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 截图总数量；`Auditing` 回调中为本次回调包含的截图数
    #[serde(rename = "SnapshotCount", default)]
    pub snapshot_count: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 各场景置信度最高值
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 固定为 `live_video`
    #[serde(rename = "Type", default)]
    pub r#type: Option<String>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<LiveAuditingSummarySceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<LiveAuditingSummarySceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<LiveAuditingSummarySceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<LiveAuditingSummarySceneInfo>,

    /// 截图审核结果
    #[serde(rename = "Snapshot", default)]
    pub snapshot: Vec<LiveAuditingSnapshotResult>,

    /// 音频片段审核结果
    #[serde(rename = "AudioSection", default)]
    pub audio_section: Vec<LiveAuditingAudioSection>,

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

/// 任务级场景汇总（命中截图张数）
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingSummarySceneInfo {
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
pub struct LiveAuditingSnapshotResult {
    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 截图时间戳，单位毫秒
    #[serde(rename = "SnapshotTime", default)]
    pub snapshot_time: Option<i64>,

    /// 识别出的文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<LiveAuditingFrameSceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<LiveAuditingFrameSceneInfo>,

    /// 政治场景审核结果
    #[serde(rename = "PoliticsInfo", default)]
    pub politics_info: Option<LiveAuditingFrameSceneInfo>,

    /// 暴恐场景审核结果
    #[serde(rename = "TerrorismInfo", default)]
    pub terrorism_info: Option<LiveAuditingFrameSceneInfo>,
}

/// 截图场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingFrameSceneInfo {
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
    pub ocr_results: Vec<LiveAuditingOcrResult>,

    /// 风险库命中详情
    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<LiveAuditingImageLibResult>,

    /// 物体检测命中详情
    #[serde(rename = "ObjectResults", default)]
    pub object_results: Vec<CiAuditingObjectResult>,
}

/// OCR 命中片段
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingOcrResult {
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

/// 截图风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingImageLibResult {
    /// 命中的风险库图片样本 ID
    #[serde(rename = "ImageId", default)]
    pub image_id: Option<String>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 音频片段审核结果
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingAudioSection {
    /// 资源 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,

    /// 识别出的文本内容
    #[serde(rename = "Text", default)]
    pub text: Option<String>,

    /// 片段时间戳，单位毫秒
    #[serde(rename = "OffsetTime", default)]
    pub offset_time: Option<i64>,

    /// 片段时长，单位毫秒
    #[serde(rename = "Duration", default)]
    pub duration: Option<i64>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(rename = "Label", default)]
    pub label: Option<String>,

    /// `0` 正常，`1` 违规，`2` 疑似
    #[serde(rename = "Result", default)]
    pub result: Option<i32>,

    /// 涉黄场景审核结果
    #[serde(rename = "PornInfo", default)]
    pub porn_info: Option<LiveAuditingAudioSceneInfo>,

    /// 广告场景审核结果
    #[serde(rename = "AdsInfo", default)]
    pub ads_info: Option<LiveAuditingAudioSceneInfo>,
}

/// 音频场景审核详情
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingAudioSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(rename = "HitFlag", default)]
    pub hit_flag: Option<i32>,

    /// 命中审核信息的置信度最高值，范围 `[0, 100]`
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,

    /// 命中的具体审核类别
    #[serde(rename = "Category", default)]
    pub category: Option<String>,

    /// 命中的关键词
    #[serde(rename = "Keywords", default)]
    pub keywords: Vec<String>,

    /// 风险库命中详情
    #[serde(rename = "LibResults", default)]
    pub lib_results: Vec<LiveAuditingTextLibResult>,
}

/// 音频文本风险库命中
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct LiveAuditingTextLibResult {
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

/// 直播审核简洁回调（`X-Ci-Content-Version: Simple`，JSON）
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/116574>
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LiveAuditingSimpleCallback {
    /// 错误码；仅失败时返回
    pub code: i32,

    /// 错误描述；仅失败时返回
    #[serde(default)]
    pub message: Option<String>,

    /// 回调数据
    #[serde(default)]
    pub data: Option<LiveAuditingSimpleCallbackData>,
}

/// 简洁回调中的 `data`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LiveAuditingSimpleCallbackData {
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

    /// 直播审核不涉及冻结，默认为 0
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
    pub porn_info: Option<LiveAuditingSimpleSceneInfo>,

    /// 广告场景审核结果
    #[serde(default)]
    pub ads_info: Option<LiveAuditingSimpleSceneInfo>,
}

/// 简洁回调中的单个场景
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LiveAuditingSimpleSceneInfo {
    /// `0` 正常，`1` 确认违规，`2` 疑似
    #[serde(default)]
    pub hit_flag: Option<i32>,

    /// 优先级最高的恶意标签，如 `Normal` / `Porn` / `Ads`
    #[serde(default)]
    pub label: Option<String>,

    /// 命中该分类的数量
    #[serde(default)]
    pub count: Option<i32>,
}

/// 直播审核详细回调（`X-Ci-Content-Version: Detail`，JSON）
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LiveAuditingDetailCallback {
    /// 回调事件名
    #[serde(rename = "EventName", default)]
    pub event_name: String,

    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: LiveAuditingDetailCallbackJob,
}

/// 详细回调中的任务详情
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LiveAuditingDetailCallbackJob {
    /// 任务详情主体
    #[serde(flatten)]
    pub job: LiveAuditingJobDetail,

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

impl<'a> CiService<'a> {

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

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FromHttpResponse;
    use anyhow::Result;

    #[test]
    fn test_create_live_auditing_request_xml() -> Result<()> {
        let req = CreateLiveAuditingJobRequest::builder()
            .input(
                LiveAuditingInput::builder()
                    .url("rtmp://example.com/live/123")
                    .data_id("id-1")
                    .user_info(CiAuditingUserInfo::builder().token_id("u1").build())
                    .build(),
            )
            .conf(
                LiveAuditingConf::builder()
                    .biz_type("biz")
                    .callback("https://callback.example.com/")
                    .callback_type(2)
                    .build(),
            )
            .storage_conf(LiveAuditingStorageConf::builder().path("live/").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert!(xml.starts_with("<Request>"));
        assert!(xml.contains("<Type>live_video</Type>"));
        assert!(xml.contains("<Url>rtmp://example.com/live/123</Url>"));
        assert!(xml.contains("<BizType>biz</BizType>"));
        assert!(xml.contains("<CallbackType>2</CallbackType>"));
        assert!(xml.contains("<Path>live/</Path>"));
        assert!(xml.contains("<TokenId>u1</TokenId>"));
        Ok(())
    }

    #[test]
    fn test_create_live_auditing_accepted_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-1</JobId>",
            "<State>Submitted</State>",
            "<Type>live_video</Type>",
            "<Url>rtmp://example.com/live/123</Url>",
            "</JobsDetail></Response>",
        );
        let resp =
            CreateLiveAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.jobs_detail.r#type.as_deref(), Some("live_video"));
        Ok(())
    }

    #[test]
    fn test_cancel_live_auditing_result_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<DataId>id-1</DataId>",
            "<JobId>job-1</JobId>",
            "<CreationTime>2019-07-07T12:12:12+0800</CreationTime>",
            "<State>Success</State>",
            "</JobsDetail></Response>",
        );
        let resp =
            CancelLiveAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        assert_eq!(resp.jobs_detail.job_id.as_deref(), Some("job-1"));
        assert_eq!(resp.jobs_detail.state.as_deref(), Some("Success"));
        Ok(())
    }

    #[test]
    fn test_describe_live_auditing_job_xml() -> Result<()> {
        let xml = concat!(
            "<Response><RequestId>req</RequestId><JobsDetail>",
            "<JobId>job-1</JobId>",
            "<State>Success</State>",
            "<Type>live_video</Type>",
            "<Label>Normal</Label>",
            "<Result>0</Result>",
            "<SnapshotCount>1</SnapshotCount>",
            "<Score>0</Score>",
            "<PornInfo><HitFlag>0</HitFlag><Count>0</Count><Score>0</Score></PornInfo>",
            "<Snapshot>",
            "<Url>http://example.com/0.jpg</Url>",
            "<SnapshotTime>1649387157000</SnapshotTime>",
            "<Text>hello</Text>",
            "<Label>Normal</Label>",
            "<Result>0</Result>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score>",
            "<OcrResults><Text>hello</Text><Keywords>foo</Keywords>",
            "<Location><X>1</X><Y>2</Y><Width>3</Width><Height>4</Height><Rotate>0</Rotate></Location>",
            "</OcrResults></PornInfo>",
            "</Snapshot>",
            "<AudioSection>",
            "<Url>http://example.com/0.mp3</Url>",
            "<OffsetTime>1649387157000</OffsetTime>",
            "<Duration>30000</Duration>",
            "<Result>0</Result>",
            "<PornInfo><HitFlag>0</HitFlag><Score>0</Score><Keywords>wc</Keywords></PornInfo>",
            "</AudioSection>",
            "</JobsDetail></Response>",
        );
        let resp =
            DescribeLiveAuditingJobResult::from_http(200, &http::HeaderMap::new(), xml.into())?;
        let detail = &resp.jobs_detail;
        assert_eq!(detail.r#type.as_deref(), Some("live_video"));
        assert_eq!(detail.snapshot_count, Some(1));
        assert_eq!(detail.snapshot[0].snapshot_time, Some(1_649_387_157_000));
        assert_eq!(
            detail.snapshot[0].porn_info.as_ref().unwrap().ocr_results[0].keywords,
            vec!["foo".to_string()]
        );
        assert_eq!(detail.audio_section[0].duration, Some(30000));
        assert_eq!(
            detail.audio_section[0].porn_info.as_ref().unwrap().keywords,
            vec!["wc".to_string()]
        );
        Ok(())
    }

    #[test]
    fn test_live_auditing_callbacks_json() -> Result<()> {
        let simple = r#"{
            "code": 0,
            "message": "success",
            "data": {
                "event": "ReviewVideo",
                "forbidden_status": 0,
                "result": 0,
                "trace_id": "job-1",
                "url": "https://example.com/live.flv",
                "porn_info": {"hit_flag": 0, "label": "", "count": 0},
                "cos_headers": {"x-cos-meta-id": "test"}
            }
        }"#;
        let simple_cb: LiveAuditingSimpleCallback = serde_json::from_str(simple)?;
        assert_eq!(simple_cb.code, 0);
        assert_eq!(
            simple_cb.data.as_ref().unwrap().event.as_deref(),
            Some("ReviewVideo")
        );

        let detail = r#"{
            "EventName": "ReviewVideo",
            "JobsDetail": {
                "JobId": "job-1",
                "State": "Success",
                "Url": "https://example.com/live.flv",
                "Label": "Normal",
                "Result": 0,
                "SnapshotCount": 1,
                "Type": "live_video",
                "PornInfo": {"HitFlag": 0, "Count": 0},
                "AdsInfo": {"HitFlag": 0, "Count": 0},
                "Snapshot": [{
                    "Url": "https://example.com/0.jpg",
                    "SnapshotTime": 41,
                    "PornInfo": {"HitFlag": 0, "Score": 0},
                    "AdsInfo": {"HitFlag": 0, "Score": 0}
                }],
                "AudioSection": [{
                    "Url": "https://example.com/0.mp3",
                    "OffsetTime": 0,
                    "Duration": 30000,
                    "PornInfo": {"HitFlag": 0},
                    "AdsInfo": {"HitFlag": 0}
                }],
                "BucketId": "examplebucket-1250000000",
                "Region": "ap-chongqing",
                "ForbidState": 0
            }
        }"#;
        let detail_cb: LiveAuditingDetailCallback = serde_json::from_str(detail)?;
        assert_eq!(detail_cb.event_name, "ReviewVideo");
        assert_eq!(
            detail_cb.jobs_detail.job.r#type.as_deref(),
            Some("live_video")
        );
        assert_eq!(
            detail_cb.jobs_detail.bucket_id.as_deref(),
            Some("examplebucket-1250000000")
        );
        Ok(())
    }
}
