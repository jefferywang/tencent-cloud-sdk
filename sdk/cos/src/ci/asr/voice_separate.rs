//! 人声分离（VoiceSeparate）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/120975>
//!   - CI：<https://cloud.tencent.com/document/product/460/84794>
//! - 任务回调：
//!   - COS：<https://cloud.tencent.com/document/product/436/120976>
//!   - CI：<https://cloud.tencent.com/document/product/460/84955>
//! - 创建模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/120977>
//!   - CI：<https://cloud.tencent.com/document/product/460/84500>
//! - 更新模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/120978>
//!   - CI：<https://cloud.tencent.com/document/product/460/84757>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use crate::FromHttpResponse;
use crate::ci::{MediaInfo, MediaResult};

/// 人声分离音频配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct VoiceSeparateAudioConfig {
    /// 编解码：`aac` / `mp3` / `flac` / `amr` / `wav`
    #[builder(into)]
    #[serde(rename = "Codec", default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    /// 采样率 Hz
    #[builder(into)]
    #[serde(
        rename = "Samplerate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub samplerate: Option<String>,
    /// 码率 Kbps
    #[builder(into)]
    #[serde(rename = "Bitrate", default, skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<String>,
    /// 声道数
    #[builder(into)]
    #[serde(rename = "Channels", default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<String>,
}

/// 人声分离参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct VoiceSeparateParams {
    /// `IsAudio` / `IsBackground` / `AudioAndBackground` / `MusicMode`
    #[builder(into)]
    #[serde(rename = "AudioMode")]
    pub audio_mode: String,
    /// 音频配置
    #[serde(rename = "AudioConfig")]
    pub audio_config: VoiceSeparateAudioConfig,
}

/// 人声分离任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct VoiceSeparateJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 任务详情输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct VoiceSeparateJobDetailInput {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 存储桶
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
}

/// 人声分离任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct VoiceSeparateOperation {
    /// 模板 ID
    #[builder(into)]
    #[serde(
        rename = "TemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub template_id: Option<String>,
    /// 模板名称（响应）
    #[builder(into)]
    #[serde(
        rename = "TemplateName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub template_name: Option<String>,
    /// 内联参数
    #[serde(
        rename = "VoiceSeparate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub voice_separate: Option<VoiceSeparateParams>,
    /// 输出
    #[serde(rename = "Output", default, skip_serializing_if = "Option::is_none")]
    pub output: Option<CiMediaOutput>,
    /// 透传用户信息
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,
    /// 任务优先级
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    pub job_level: Option<String>,
    /// 媒体信息（响应）
    #[serde(rename = "MediaInfo", default, skip_serializing)]
    pub media_info: Option<MediaInfo>,
    /// 媒体结果（响应）
    #[serde(rename = "MediaResult", default, skip_serializing)]
    pub media_result: Option<MediaResult>,
}

/// 提交人声分离任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateVoiceSeparateJobRequest {
    /// Tag，固定 `VoiceSeparate`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: VoiceSeparateJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: VoiceSeparateOperation,
    /// 回调格式
    #[builder(into)]
    #[serde(
        rename = "CallBackFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_format: Option<String>,
    /// 回调类型
    #[builder(into)]
    #[serde(
        rename = "CallBackType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_type: Option<String>,
    /// 回调地址
    #[builder(into)]
    #[serde(rename = "CallBack", default, skip_serializing_if = "Option::is_none")]
    pub call_back: Option<String>,
    /// 回调 TDMQ 配置
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreateVoiceSeparateJobRequest {
    fn default() -> Self {
        Self {
            tag: "VoiceSeparate".into(),
            input: VoiceSeparateJobInput::default(),
            operation: VoiceSeparateOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 人声分离任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct VoiceSeparateJobDetail {
    /// 错误码
    #[serde(rename = "Code", default)]
    pub code: Option<String>,
    /// 错误描述
    #[serde(rename = "Message", default)]
    pub message: Option<String>,
    /// 任务 ID
    #[serde(rename = "JobId", default)]
    pub job_id: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 创建时间
    #[serde(rename = "CreationTime", default)]
    pub creation_time: Option<String>,
    /// 开始时间
    #[serde(rename = "StartTime", default)]
    pub start_time: Option<String>,
    /// 结束时间
    #[serde(rename = "EndTime", default)]
    pub end_time: Option<String>,
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 队列类型
    #[serde(rename = "QueueType", default)]
    pub queue_type: Option<String>,
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<VoiceSeparateJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<VoiceSeparateOperation>,
}

/// 提交人声分离任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateVoiceSeparateJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<VoiceSeparateJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeVoiceSeparateJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<VoiceSeparateJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 人声分离任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/120976>
/// - CI：<https://cloud.tencent.com/document/product/460/84955>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct VoiceSeparateJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<VoiceSeparateJobDetail>,
}

/// 创建 / 更新人声分离模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateVoiceSeparateTemplateRequest {
    /// Tag，固定 `VoiceSeparate`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 模板名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,
    /// 输出音频模式
    #[builder(into)]
    #[serde(rename = "AudioMode")]
    pub audio_mode: String,
    /// 音频配置
    #[serde(rename = "AudioConfig")]
    pub audio_config: VoiceSeparateAudioConfig,
}

impl Default for CreateVoiceSeparateTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "VoiceSeparate".into(),
            name: String::new(),
            audio_mode: String::new(),
            audio_config: VoiceSeparateAudioConfig::default(),
        }
    }
}

/// 人声分离模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct VoiceSeparateTemplateInfo {
    /// 模板 ID
    #[serde(rename = "TemplateId", default)]
    pub template_id: Option<String>,
    /// 名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 存储桶
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 属性
    #[serde(rename = "Category", default)]
    pub category: Option<String>,
    /// Tag
    #[serde(rename = "Tag", default)]
    pub tag: Option<String>,
    /// 更新时间
    #[serde(rename = "UpdateTime", default)]
    pub update_time: Option<String>,
    /// 创建时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 模板参数
    #[serde(rename = "VoiceSeparate", default)]
    pub voice_separate: Option<VoiceSeparateParams>,
}

/// 创建 / 更新人声分离模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateVoiceSeparateTemplateResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 模板
    #[serde(rename = "Template", default)]
    pub template: Option<VoiceSeparateTemplateInfo>,
}
