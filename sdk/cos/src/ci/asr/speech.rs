//! 语音识别（SpeechRecognition）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/120990>
//!   - CI：<https://cloud.tencent.com/document/product/460/84798>
//! - 任务回调：
//!   - COS：<https://cloud.tencent.com/document/product/436/120991>
//!   - CI：<https://cloud.tencent.com/document/product/460/84959>
//! - 创建模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/120992>
//!   - CI：<https://cloud.tencent.com/document/product/460/84498>
//! - 更新模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/120993>
//!   - CI：<https://cloud.tencent.com/document/product/460/84759>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use crate::FromHttpResponse;

/// 语音识别参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct SpeechRecognitionParams {
    /// 是否开启极速 ASR：`true` / `false`
    #[builder(into)]
    #[serde(rename = "FlashAsr", default, skip_serializing_if = "Option::is_none")]
    pub flash_asr: Option<String>,
    /// 引擎模型类型
    #[builder(into)]
    #[serde(rename = "EngineModelType")]
    pub engine_model_type: String,
    /// 声道数
    #[builder(into)]
    #[serde(
        rename = "ChannelNum",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub channel_num: Option<String>,
    /// 识别结果返回形式
    #[builder(into)]
    #[serde(
        rename = "ResTextFormat",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub res_text_format: Option<String>,
    /// 过滤脏词
    #[builder(into)]
    #[serde(
        rename = "FilterDirty",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_dirty: Option<String>,
    /// 过滤语气词
    #[builder(into)]
    #[serde(
        rename = "FilterModal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_modal: Option<String>,
    /// 阿拉伯数字转换
    #[builder(into)]
    #[serde(
        rename = "ConvertNumMode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub convert_num_mode: Option<String>,
    /// 说话人分离
    #[builder(into)]
    #[serde(
        rename = "SpeakerDiarization",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub speaker_diarization: Option<String>,
    /// 说话人数量
    #[builder(into)]
    #[serde(
        rename = "SpeakerNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub speaker_number: Option<String>,
    /// 过滤标点
    #[builder(into)]
    #[serde(
        rename = "FilterPunc",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_punc: Option<String>,
    /// 输出文件类型：`txt` / `srt`
    #[builder(into)]
    #[serde(
        rename = "OutputFileType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub output_file_type: Option<String>,
    /// 极速 ASR 音频格式
    #[builder(into)]
    #[serde(rename = "Format", default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// 是否仅识别首个声道
    #[builder(into)]
    #[serde(
        rename = "FirstChannelOnly",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub first_channel_only: Option<String>,
    /// 词级别时间戳
    #[builder(into)]
    #[serde(rename = "WordInfo", default, skip_serializing_if = "Option::is_none")]
    pub word_info: Option<String>,
    /// 单标点最多字数
    #[builder(into)]
    #[serde(
        rename = "SentenceMaxLength",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sentence_max_length: Option<String>,
}

/// 语音识别任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct SpeechRecognitionJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
}

/// 任务详情输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct SpeechRecognitionJobDetailInput {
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

/// 词级别详情
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct SpeechRecognitionWord {
    /// 词文本
    #[serde(rename = "Word", default)]
    pub word: Option<String>,
    /// 开始偏移 ms
    #[serde(rename = "OffsetStartMs", default)]
    pub offset_start_ms: Option<String>,
    /// 结束偏移 ms
    #[serde(rename = "OffsetEndMs", default)]
    pub offset_end_ms: Option<String>,
}

/// 句子级识别详情
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct SpeechRecognitionResultDetail {
    /// 最终句子
    #[serde(rename = "FinalSentence", default)]
    pub final_sentence: Option<String>,
    /// 中间结果
    #[serde(rename = "SliceSentence", default)]
    pub slice_sentence: Option<String>,
    /// 开始 ms
    #[serde(rename = "StartMs", default)]
    pub start_ms: Option<String>,
    /// 结束 ms
    #[serde(rename = "EndMs", default)]
    pub end_ms: Option<String>,
    /// 词个数
    #[serde(rename = "WordsNum", default)]
    pub words_num: Option<String>,
    /// 语速
    #[serde(rename = "SpeechSpeed", default)]
    pub speech_speed: Option<String>,
    /// 说话人 / 声道 Id
    #[serde(rename = "SpeakerId", default)]
    pub speaker_id: Option<String>,
    /// 词详情
    #[serde(rename = "Words", default)]
    pub words: Vec<SpeechRecognitionWord>,
}

/// 极速 ASR 词
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FlashAsrWord {
    /// 词文本
    #[serde(rename = "word", default)]
    pub word: Option<String>,
    /// 开始时间
    #[serde(rename = "start_time", default)]
    pub start_time: Option<i64>,
    /// 结束时间
    #[serde(rename = "end_time", default)]
    pub end_time: Option<i64>,
}

/// 极速 ASR 句子
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FlashAsrSentence {
    /// 文本
    #[serde(rename = "text", default)]
    pub text: Option<String>,
    /// 开始时间
    #[serde(rename = "start_time", default)]
    pub start_time: Option<i64>,
    /// 结束时间
    #[serde(rename = "end_time", default)]
    pub end_time: Option<i64>,
    /// 说话人 Id
    #[serde(rename = "speaker_id", default)]
    pub speaker_id: Option<i32>,
    /// 词列表
    #[serde(rename = "word_list", default)]
    pub word_list: Vec<FlashAsrWord>,
}

/// 极速 ASR 声道结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct FlashAsrResult {
    /// 声道 Id
    #[serde(rename = "channel_id", default)]
    pub channel_id: Option<i32>,
    /// 完整文本
    #[serde(rename = "text", default)]
    pub text: Option<String>,
    /// 句子列表
    #[serde(rename = "sentence_list", default)]
    pub sentence_list: Vec<FlashAsrSentence>,
}

/// 语音识别结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct SpeechRecognitionResult {
    /// 音频时长（秒）
    #[serde(rename = "AudioTime", default)]
    pub audio_time: Option<String>,
    /// 识别结果文本
    #[serde(rename = "Result", default)]
    pub result: Option<String>,
    /// 输出对象名
    #[serde(rename = "ObjectName", default)]
    pub object_name: Option<String>,
    /// 详情对象名
    #[serde(rename = "DetailObjectName", default)]
    pub detail_object_name: Option<String>,
    /// 极速识别结果
    #[serde(rename = "FlashResult", default)]
    pub flash_result: Vec<FlashAsrResult>,
    /// 识别详情
    #[serde(rename = "ResultDetail", default)]
    pub result_detail: Vec<SpeechRecognitionResultDetail>,
}

/// 语音识别任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct SpeechRecognitionOperation {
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
        rename = "SpeechRecognition",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub speech_recognition: Option<SpeechRecognitionParams>,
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
    /// 识别结果（响应）
    #[serde(rename = "SpeechRecognitionResult", default, skip_serializing)]
    pub speech_recognition_result: Option<SpeechRecognitionResult>,
}

/// 提交语音识别任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateSpeechRecognitionJobRequest {
    /// Tag，固定 `SpeechRecognition`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: SpeechRecognitionJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: SpeechRecognitionOperation,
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

impl Default for CreateSpeechRecognitionJobRequest {
    fn default() -> Self {
        Self {
            tag: "SpeechRecognition".into(),
            input: SpeechRecognitionJobInput::default(),
            operation: SpeechRecognitionOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 语音识别任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct SpeechRecognitionJobDetail {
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
    pub input: Option<SpeechRecognitionJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<SpeechRecognitionOperation>,
}

/// 提交语音识别任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateSpeechRecognitionJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<SpeechRecognitionJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeSpeechRecognitionJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<SpeechRecognitionJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 语音识别任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/120991>
/// - CI：<https://cloud.tencent.com/document/product/460/84959>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct SpeechRecognitionJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<SpeechRecognitionJobDetail>,
}

/// 创建 / 更新语音识别模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateSpeechRecognitionTemplateRequest {
    /// Tag，固定 `SpeechRecognition`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 模板名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,
    /// 识别参数
    #[serde(rename = "SpeechRecognition")]
    pub speech_recognition: SpeechRecognitionParams,
}

impl Default for CreateSpeechRecognitionTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "SpeechRecognition".into(),
            name: String::new(),
            speech_recognition: SpeechRecognitionParams::default(),
        }
    }
}

/// 语音识别模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct SpeechRecognitionTemplateInfo {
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
    /// 识别参数
    #[serde(rename = "SpeechRecognition", default)]
    pub speech_recognition: Option<SpeechRecognitionParams>,
}

/// 创建 / 更新语音识别模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateSpeechRecognitionTemplateResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 模板
    #[serde(rename = "Template", default)]
    pub template: Option<SpeechRecognitionTemplateInfo>,
}
