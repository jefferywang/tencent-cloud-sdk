//! 视频合成（VideoSynthesis）任务 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/115924> · CI <https://cloud.tencent.com/document/product/460/96717>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/121080> · CI <https://cloud.tencent.com/document/product/460/96832>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::params::*;
use crate::FromHttpResponse;

/// 合成片段
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoSynthesisSpliceInfo {
    #[builder(into)]
    #[serde(rename = "Url")]
    /// URL
    pub url: String,
    #[builder(into)]
    #[serde(rename = "X", default, skip_serializing_if = "Option::is_none")]
    /// 横坐标
    pub x: Option<String>,
    #[builder(into)]
    #[serde(rename = "Y", default, skip_serializing_if = "Option::is_none")]
    /// 纵坐标
    pub y: Option<String>,
    #[builder(into)]
    #[serde(rename = "Width", default, skip_serializing_if = "Option::is_none")]
    /// 宽度
    pub width: Option<String>,
    #[builder(into)]
    #[serde(rename = "Height", default, skip_serializing_if = "Option::is_none")]
    /// 高度
    pub height: Option<String>,
    #[builder(into)]
    #[serde(rename = "Name", default, skip_serializing_if = "Option::is_none")]
    /// 名称
    pub name: Option<String>,
}

/// 视频合成参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoSynthesisParams {
    /// `true` / `false`
    #[builder(into)]
    #[serde(
        rename = "KeepAudioTrack",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub keep_audio_track: Option<String>,
    #[builder(default)]
    #[serde(rename = "SpliceInfo", default, skip_serializing_if = "Vec::is_empty")]
    /// 合成片段列表
    pub splice_info: Vec<MediaVideoSynthesisSpliceInfo>,
}

/// 视频合成任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoSynthesisOperation {
    #[serde(rename = "VideoSynthesis")]
    /// 视频合成参数
    pub video_synthesis: MediaVideoSynthesisParams,
    #[builder(into)]
    #[serde(
        rename = "TranscodeTemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 转码模板 ID
    pub transcode_template_id: Option<String>,
    #[serde(rename = "Transcode", default, skip_serializing_if = "Option::is_none")]
    /// 转码参数
    pub transcode: Option<MediaTranscodeParams>,
    #[builder(default)]
    #[serde(
        rename = "WatermarkTemplateId",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 水印模板 ID 列表
    pub watermark_template_id: Vec<String>,
    #[builder(default)]
    #[serde(rename = "Watermark", default, skip_serializing_if = "Vec::is_empty")]
    /// 水印参数
    pub watermark: Vec<MediaWatermark>,
    #[serde(rename = "Output", default, skip_serializing_if = "Option::is_none")]
    /// 输出配置
    pub output: Option<CiMediaOutput>,
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    /// 透传用户信息
    pub user_data: Option<String>,
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    /// 任务优先级
    pub job_level: Option<String>,
    #[serde(rename = "MediaInfo", default, skip_serializing)]
    /// 媒体信息
    pub media_info: Option<MediaInfo>,
    #[serde(rename = "MediaResult", default, skip_serializing)]
    /// 媒体结果
    pub media_result: Option<MediaResult>,
}

/// 提交视频合成任务（无 Input）
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaVideoSynthesisJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaVideoSynthesisOperation,
    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调格式（JSON / XML）
    pub call_back_format: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调类型（Url / TDMQ）
    pub call_back_type: Option<String>,
    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    /// 回调地址
    pub call_back: Option<String>,
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 回调 TDMQ 配置
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreateMediaVideoSynthesisJobRequest {
    fn default() -> Self {
        Self {
            tag: "VideoSynthesis".into(),
            operation: MediaVideoSynthesisOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 视频合成任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaVideoSynthesisJobDetail {
    #[serde(rename = "Code", default)]
    /// 错误码
    pub code: Option<String>,
    #[serde(rename = "Message", default)]
    /// 错误描述 / 消息
    pub message: Option<String>,
    #[serde(rename = "JobId", default)]
    /// 任务 ID
    pub job_id: Option<String>,
    #[serde(rename = "Tag", default)]
    /// Tag
    pub tag: Option<String>,
    #[serde(rename = "State", default)]
    /// 状态
    pub state: Option<String>,
    #[serde(rename = "Progress", default)]
    /// 进度（百分比）
    pub progress: Option<String>,
    #[serde(rename = "CreationTime", default)]
    /// 创建时间
    pub creation_time: Option<String>,
    #[serde(rename = "StartTime", default)]
    /// 开始时间
    pub start_time: Option<String>,
    #[serde(rename = "EndTime", default)]
    /// 结束时间
    pub end_time: Option<String>,
    #[serde(rename = "QueueId", default)]
    /// 队列 ID
    pub queue_id: Option<String>,
    #[serde(rename = "Operation", default)]
    /// 操作规则
    pub operation: Option<MediaVideoSynthesisOperation>,
}

/// 视频合成任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaVideoSynthesisJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaVideoSynthesisJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaVideoSynthesisJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaVideoSynthesisJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 视频合成回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaVideoSynthesisJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaVideoSynthesisJobDetail>,
}
