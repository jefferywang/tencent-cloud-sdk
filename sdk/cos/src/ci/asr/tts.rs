//! 语音合成（Tts）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/120985>
//!   - CI：<https://cloud.tencent.com/document/product/460/84797>
//! - 任务回调：
//!   - COS：<https://cloud.tencent.com/document/product/436/120986>
//!   - CI：<https://cloud.tencent.com/document/product/460/84958>
//! - 创建模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/120987>
//!   - CI：<https://cloud.tencent.com/document/product/460/84499>
//! - 更新模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/120988>
//!   - CI：<https://cloud.tencent.com/document/product/460/84758>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use crate::FromHttpResponse;
use crate::ci::{MediaInfo, MediaResult};

/// 语音合成模板参数（模板请求字段 / 任务内联 TtsTpl）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct TtsTplParams {
    /// `Async` / `Sync`
    #[builder(into)]
    #[serde(rename = "Mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// `wav` / `mp3` / `pcm`
    #[builder(into)]
    #[serde(rename = "Codec", default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    /// 音色
    #[builder(into)]
    #[serde(rename = "VoiceType", default, skip_serializing_if = "Option::is_none")]
    pub voice_type: Option<String>,
    /// 音量 [-10, 10]
    #[builder(into)]
    #[serde(rename = "Volume", default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
    /// 语速 [50, 200]
    #[builder(into)]
    #[serde(rename = "Speed", default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
    /// 情绪
    #[builder(into)]
    #[serde(rename = "Emotion", default, skip_serializing_if = "Option::is_none")]
    pub emotion: Option<String>,
}

/// 语音合成任务配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct TtsConfig {
    /// `Url` / `Text`
    #[builder(into)]
    #[serde(rename = "InputType")]
    pub input_type: String,
    /// 文本或 COS URL
    #[builder(into)]
    #[serde(rename = "Input")]
    pub input: String,
}

/// 语音合成任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct TtsOperation {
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
    /// 内联合成参数
    #[serde(rename = "TtsTpl", default, skip_serializing_if = "Option::is_none")]
    pub tts_tpl: Option<TtsTplParams>,
    /// 任务输入配置
    #[serde(rename = "TtsConfig")]
    pub tts_config: TtsConfig,
    /// 输出
    #[serde(rename = "Output")]
    pub output: CiMediaOutput,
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

/// 提交语音合成任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateTtsJobRequest {
    /// Tag，固定 `Tts`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: TtsOperation,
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

impl Default for CreateTtsJobRequest {
    fn default() -> Self {
        Self {
            tag: "Tts".into(),
            operation: TtsOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 语音合成任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct TtsJobDetail {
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
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<TtsOperation>,
}

/// 提交语音合成任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateTtsJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<TtsJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeTtsJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<TtsJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 语音合成任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/120986>
/// - CI：<https://cloud.tencent.com/document/product/460/84958>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct TtsJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<TtsJobDetail>,
}

/// 创建 / 更新语音合成模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateTtsTemplateRequest {
    /// Tag，固定 `Tts`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 模板名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,
    /// 处理模式
    #[builder(into)]
    #[serde(rename = "Mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// 音频格式
    #[builder(into)]
    #[serde(rename = "Codec", default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    /// 音色
    #[builder(into)]
    #[serde(rename = "VoiceType", default, skip_serializing_if = "Option::is_none")]
    pub voice_type: Option<String>,
    /// 音量
    #[builder(into)]
    #[serde(rename = "Volume", default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
    /// 语速
    #[builder(into)]
    #[serde(rename = "Speed", default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
    /// 情绪
    #[builder(into)]
    #[serde(rename = "Emotion", default, skip_serializing_if = "Option::is_none")]
    pub emotion: Option<String>,
}

impl Default for CreateTtsTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "Tts".into(),
            name: String::new(),
            mode: None,
            codec: None,
            voice_type: None,
            volume: None,
            speed: None,
            emotion: None,
        }
    }
}

/// 语音合成模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct TtsTemplateInfo {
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
    #[serde(rename = "TtsTpl", default)]
    pub tts_tpl: Option<TtsTplParams>,
}

/// 创建 / 更新语音合成模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateTtsTemplateResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 模板
    #[serde(rename = "Template", default)]
    pub template: Option<TtsTemplateInfo>,
}
