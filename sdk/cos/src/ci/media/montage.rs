//! 精彩集锦（VideoMontage）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/120964> · CI <https://cloud.tencent.com/document/product/460/84778>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/120965> · CI <https://cloud.tencent.com/document/product/460/84813>
//! - 创建模板：COS <https://cloud.tencent.com/document/product/436/115947> · CI <https://cloud.tencent.com/document/product/460/84724>
//! - 更新模板：COS <https://cloud.tencent.com/document/product/436/120966> · CI <https://cloud.tencent.com/document/product/460/84747>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::jobs::MediaJobDetailInput;
use super::params::*;
use crate::FromHttpResponse;

/// 精彩集锦参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoMontageParams {
    #[builder(into)]
    #[serde(rename = "Duration", default, skip_serializing_if = "Option::is_none")]
    /// 时长
    pub duration: Option<String>,
    #[serde(rename = "Container")]
    /// 封装格式
    pub container: MediaContainer,
    #[serde(rename = "Video")]
    /// 视频参数
    pub video: MediaVideo,
    #[serde(rename = "Audio", default, skip_serializing_if = "Option::is_none")]
    /// 音频参数
    pub audio: Option<MediaAudio>,
    /// `Video` / `Soccer`
    #[builder(into)]
    #[serde(rename = "Scene", default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    #[serde(rename = "AudioMix", default, skip_serializing_if = "Option::is_none")]
    /// 混音参数
    pub audio_mix: Option<MediaAudioMix>,
    #[builder(default)]
    #[serde(
        rename = "AudioMixArray",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 混音参数数组
    pub audio_mix_array: Vec<MediaAudioMix>,
}

/// 精彩集锦任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoMontageOperation {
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
        rename = "VideoMontage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 精彩集锦参数
    pub video_montage: Option<MediaVideoMontageParams>,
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

/// 精彩集锦任务输入（支持 Object / Url）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoMontageInput {
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    /// 对象键
    pub object: Option<String>,
    #[builder(into)]
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    /// URL
    pub url: Option<String>,
}

/// 提交精彩集锦任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaVideoMontageJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaVideoMontageInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaVideoMontageOperation,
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

impl Default for CreateMediaVideoMontageJobRequest {
    fn default() -> Self {
        Self {
            tag: "VideoMontage".into(),
            input: MediaVideoMontageInput::default(),
            operation: MediaVideoMontageOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 精彩集锦任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaVideoMontageJobDetail {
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
    pub operation: Option<MediaVideoMontageOperation>,
}

/// 精彩集锦任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaVideoMontageJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaVideoMontageJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaVideoMontageJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaVideoMontageJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 精彩集锦回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaVideoMontageJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaVideoMontageJobDetail>,
}

/// 创建 / 更新精彩集锦模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaVideoMontageTemplateRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[builder(into)]
    #[serde(rename = "Name")]
    /// 名称
    pub name: String,
    #[builder(into)]
    #[serde(rename = "Duration", default, skip_serializing_if = "Option::is_none")]
    /// 时长
    pub duration: Option<String>,
    #[serde(rename = "Container")]
    /// 封装格式
    pub container: MediaContainer,
    #[serde(rename = "Video")]
    /// 视频参数
    pub video: MediaVideo,
    #[serde(rename = "Audio", default, skip_serializing_if = "Option::is_none")]
    /// 音频参数
    pub audio: Option<MediaAudio>,
    #[builder(into)]
    #[serde(rename = "Scene", default, skip_serializing_if = "Option::is_none")]
    /// 场景
    pub scene: Option<String>,
    #[serde(rename = "AudioMix", default, skip_serializing_if = "Option::is_none")]
    /// 混音参数
    pub audio_mix: Option<MediaAudioMix>,
    #[builder(default)]
    #[serde(
        rename = "AudioMixArray",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 混音参数数组
    pub audio_mix_array: Vec<MediaAudioMix>,
}

impl Default for CreateMediaVideoMontageTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "VideoMontage".into(),
            name: String::new(),
            duration: None,
            container: MediaContainer::default(),
            video: MediaVideo::default(),
            audio: None,
            scene: None,
            audio_mix: None,
            audio_mix_array: Vec::new(),
        }
    }
}

/// 精彩集锦模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaVideoMontageTemplateInfo {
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
    #[serde(rename = "VideoMontage", default)]
    /// 精彩集锦参数
    pub video_montage: Option<MediaVideoMontageParams>,
}

/// 创建 / 更新精彩集锦模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaVideoMontageTemplateResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "Template", default)]
    /// 模板详情
    pub template: Option<MediaVideoMontageTemplateInfo>,
}
