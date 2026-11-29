//! 音视频拼接（Concat）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/120959> · CI <https://cloud.tencent.com/document/product/460/84788>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/120960> · CI <https://cloud.tencent.com/document/product/460/84945>
//! - 创建模板：COS <https://cloud.tencent.com/document/product/436/120961> · CI <https://cloud.tencent.com/document/product/460/84730>
//! - 更新模板：COS <https://cloud.tencent.com/document/product/436/120962> · CI <https://cloud.tencent.com/document/product/460/84752>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::*;
use crate::FromHttpResponse;

/// 拼接片段
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaConcatFragment {
    #[builder(into)]
    #[serde(rename = "Url")]
    /// URL
    pub url: String,
    /// `Start` / `End`（模板）或索引位置（任务）
    #[builder(into)]
    #[serde(rename = "Mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "FragmentIndex",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 片段索引
    pub fragment_index: Option<String>,
    #[builder(into)]
    #[serde(rename = "StartTime", default, skip_serializing_if = "Option::is_none")]
    /// 开始时间
    pub start_time: Option<String>,
    #[builder(into)]
    #[serde(rename = "EndTime", default, skip_serializing_if = "Option::is_none")]
    /// 结束时间
    pub end_time: Option<String>,
    #[builder(into)]
    #[serde(rename = "Duration", default, skip_serializing_if = "Option::is_none")]
    /// 时长
    pub duration: Option<String>,
}

/// 转场参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSceneChangeInfo {
    #[builder(into)]
    #[serde(rename = "Mode")]
    /// 模式
    pub mode: String,
    #[builder(into)]
    #[serde(rename = "Time", default, skip_serializing_if = "Option::is_none")]
    /// 时间
    pub time: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "TransitionType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 转场类型
    pub transition_type: Option<String>,
}

/// 拼接模板参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaConcatTemplate {
    #[builder(default)]
    #[serde(
        rename = "ConcatFragment",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 拼接片段列表
    pub concat_fragment: Vec<MediaConcatFragment>,
    #[serde(rename = "Audio", default, skip_serializing_if = "Option::is_none")]
    /// 音频参数
    pub audio: Option<MediaAudio>,
    #[serde(rename = "Video", default, skip_serializing_if = "Option::is_none")]
    /// 视频参数
    pub video: Option<MediaVideo>,
    #[serde(rename = "Container")]
    /// 封装格式
    pub container: MediaContainer,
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
    #[builder(into)]
    #[serde(rename = "Index", default, skip_serializing_if = "Option::is_none")]
    /// 索引
    pub index: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "DirectConcat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否直接拼接
    pub direct_concat: Option<String>,
    #[serde(
        rename = "SceneChangeInfo",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 转场参数
    pub scene_change_info: Option<MediaSceneChangeInfo>,
}

/// 拼接任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaConcatOperation {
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
        rename = "ConcatTemplate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 拼接参数
    pub concat_template: Option<MediaConcatTemplate>,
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

/// 提交拼接任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaConcatJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaConcatOperation,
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

impl Default for CreateMediaConcatJobRequest {
    fn default() -> Self {
        Self {
            tag: "Concat".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaConcatOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 拼接任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaConcatJobDetail {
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
    pub operation: Option<MediaConcatOperation>,
}

/// 拼接任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaConcatJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaConcatJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaConcatJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaConcatJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 拼接任务回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaConcatJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaConcatJobDetail>,
}

/// 创建 / 更新拼接模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaConcatTemplateRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[builder(into)]
    #[serde(rename = "Name")]
    /// 名称
    pub name: String,
    #[serde(rename = "ConcatTemplate")]
    /// 拼接参数
    pub concat_template: MediaConcatTemplate,
}

impl Default for CreateMediaConcatTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "Concat".into(),
            name: String::new(),
            concat_template: MediaConcatTemplate::default(),
        }
    }
}

/// 拼接模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaConcatTemplateInfo {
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
    #[serde(rename = "ConcatTemplate", default)]
    /// 拼接参数
    pub concat_template: Option<MediaConcatTemplate>,
}

/// 创建 / 更新拼接模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaConcatTemplateResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "Template", default)]
    /// 模板详情
    pub template: Option<MediaConcatTemplateInfo>,
}
