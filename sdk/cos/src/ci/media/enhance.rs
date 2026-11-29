//! 画质增强（VideoEnhance）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/115918> · CI <https://cloud.tencent.com/document/product/460/84775>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/121042> · CI <https://cloud.tencent.com/document/product/460/84810>
//! - 创建模板：COS <https://cloud.tencent.com/document/product/436/121043> · CI <https://cloud.tencent.com/document/product/460/84722>
//! - 更新模板：COS <https://cloud.tencent.com/document/product/436/121044> · CI <https://cloud.tencent.com/document/product/460/84745>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::*;
use crate::FromHttpResponse;

/// 超分辨率
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSuperResolution {
    /// `sdtohd` / `Enhance`
    #[builder(into)]
    #[serde(
        rename = "Resolution",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub resolution: Option<String>,
    /// `base` / `low`
    #[builder(into)]
    #[serde(rename = "Bitrate", default, skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<String>,
    /// `true` / `false`
    #[builder(into)]
    #[serde(rename = "Enabled", default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<String>,
    #[builder(into)]
    #[serde(rename = "Version", default, skip_serializing_if = "Option::is_none")]
    /// 版本
    pub version: Option<String>,
}

/// SDR 转 HDR
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSDRtoHDR {
    /// `HDR10` / `HLG`
    #[builder(into)]
    #[serde(rename = "HdrMode", default, skip_serializing_if = "Option::is_none")]
    pub hdr_mode: Option<String>,
}

/// 色彩增强
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaColorEnhance {
    #[builder(into)]
    #[serde(rename = "Contrast", default, skip_serializing_if = "Option::is_none")]
    /// 对比度
    pub contrast: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "Correction",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 色彩校正
    pub correction: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "Saturation",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 饱和度
    pub saturation: Option<String>,
}

/// 细节增强
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaMsSharpen {
    #[builder(into)]
    #[serde(
        rename = "SharpenLevel",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 锐化级别
    pub sharpen_level: Option<String>,
}

/// 插帧
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaFrameEnhance {
    #[builder(into)]
    #[serde(rename = "FrameRate", default, skip_serializing_if = "Option::is_none")]
    /// 目标帧率
    pub frame_rate: Option<String>,
}

/// 画质增强参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoEnhanceParams {
    #[serde(rename = "Transcode", default, skip_serializing_if = "Option::is_none")]
    /// 转码参数
    pub transcode: Option<MediaTranscodeParams>,
    #[serde(
        rename = "SuperResolution",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 超分辨率
    pub super_resolution: Option<MediaSuperResolution>,
    #[serde(rename = "SDRtoHDR", default, skip_serializing_if = "Option::is_none")]
    /// SDR 转 HDR
    pub sdr_to_hdr: Option<MediaSDRtoHDR>,
    #[serde(
        rename = "ColorEnhance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 色彩增强
    pub color_enhance: Option<MediaColorEnhance>,
    #[serde(rename = "MsSharpen", default, skip_serializing_if = "Option::is_none")]
    /// 细节增强
    pub ms_sharpen: Option<MediaMsSharpen>,
    #[serde(
        rename = "FrameEnhance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 插帧
    pub frame_enhance: Option<MediaFrameEnhance>,
}

/// 画质增强任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoEnhanceOperation {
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
        rename = "TemplateName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 模板名称
    pub template_name: Option<String>,
    #[serde(
        rename = "VideoEnhance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 画质增强参数
    pub video_enhance: Option<MediaVideoEnhanceParams>,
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

/// 提交画质增强任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaVideoEnhanceJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaVideoEnhanceOperation,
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

impl Default for CreateMediaVideoEnhanceJobRequest {
    fn default() -> Self {
        Self {
            tag: "VideoEnhance".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaVideoEnhanceOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 画质增强任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaVideoEnhanceJobDetail {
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
    #[serde(rename = "QueueType", default)]
    /// 队列类型
    pub queue_type: Option<String>,
    #[serde(rename = "Input", default)]
    /// 输入
    pub input: Option<MediaJobDetailInput>,
    #[serde(rename = "Operation", default)]
    /// 操作规则
    pub operation: Option<MediaVideoEnhanceOperation>,
}

/// 画质增强任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaVideoEnhanceJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaVideoEnhanceJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaVideoEnhanceJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaVideoEnhanceJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 画质增强回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaVideoEnhanceJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaVideoEnhanceJobDetail>,
}

/// 创建 / 更新画质增强模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaVideoEnhanceTemplateRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[builder(into)]
    #[serde(rename = "Name")]
    /// 名称
    pub name: String,
    #[serde(rename = "VideoEnhance")]
    /// 画质增强参数
    pub video_enhance: MediaVideoEnhanceParams,
}

impl Default for CreateMediaVideoEnhanceTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "VideoEnhance".into(),
            name: String::new(),
            video_enhance: MediaVideoEnhanceParams::default(),
        }
    }
}

/// 画质增强模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaVideoEnhanceTemplateInfo {
    #[serde(rename = "TemplateId", default)]
    /// 模板 ID
    pub template_id: Option<String>,
    #[serde(rename = "Name", default)]
    /// 名称
    pub name: Option<String>,
    #[serde(rename = "BucketId", default)]
    /// 所属存储桶
    pub bucket_id: Option<String>,
    #[serde(rename = "Category", default)]
    /// 模板属性（Custom / Official）
    pub category: Option<String>,
    #[serde(rename = "Tag", default)]
    /// Tag
    pub tag: Option<String>,
    #[serde(rename = "UpdateTime", default)]
    /// 更新时间
    pub update_time: Option<String>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
    #[serde(rename = "VideoEnhance", default)]
    /// 画质增强参数
    pub video_enhance: Option<MediaVideoEnhanceParams>,
}

/// 创建 / 更新画质增强模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaVideoEnhanceTemplateResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "Template", default)]
    /// 模板详情
    pub template: Option<MediaVideoEnhanceTemplateInfo>,
}
