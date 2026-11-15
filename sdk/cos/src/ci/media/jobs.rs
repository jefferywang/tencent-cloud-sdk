//! 媒体处理异步任务类型
//!
//! 官方文档：
//! - 转码：<https://cloud.tencent.com/document/product/436/119461>
//! - 闲时转码：<https://cloud.tencent.com/document/product/436/119476>
//! - 极速高清：<https://cloud.tencent.com/document/product/436/119471>
//! - MediaInfo：<https://cloud.tencent.com/document/product/436/115305>
//! - GeneratePlayList：<https://cloud.tencent.com/document/product/436/119468>
//! - Segment：<https://cloud.tencent.com/document/product/436/120954>
//! - DNA：<https://cloud.tencent.com/document/product/436/115311>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::params::*;
use crate::FromHttpResponse;

/// 媒体处理任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaProcessJobInput {
    #[builder(into)]
    #[serde(rename = "Object")]
    /// 对象键
    pub object: String,
}

/// 媒体任务详情输入（响应）
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaJobDetailInput {
    #[serde(rename = "Region", default)]
    /// 地域
    pub region: Option<String>,
    #[serde(rename = "BucketId", default)]
    /// 所属存储桶
    pub bucket_id: Option<String>,
    #[serde(rename = "Object", default)]
    /// 对象键
    pub object: Option<String>,
}

/// 转码任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaTranscodeOperation {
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
    #[serde(
        rename = "RemoveWatermark",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// remove watermark
    pub remove_watermark: Option<MediaRemoveWatermark>,
    #[serde(rename = "Subtitles", default, skip_serializing_if = "Option::is_none")]
    /// Subtitles
    pub subtitles: Option<MediaSubtitles>,
    #[serde(
        rename = "DigitalWatermark",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 数字水印参数
    pub digital_watermark: Option<MediaDigitalWatermark>,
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
    /// 闲时转码标记 `true`/`false`
    #[builder(into)]
    #[serde(
        rename = "FreeTranscode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub free_transcode: Option<String>,
    #[serde(rename = "MediaInfo", default, skip_serializing)]
    /// 媒体信息
    pub media_info: Option<MediaInfo>,
    #[serde(rename = "MediaResult", default, skip_serializing)]
    /// 媒体结果
    pub media_result: Option<MediaResult>,
}

/// 提交转码 / 闲时转码 / 极速高清任务请求（Tag=`Transcode`）
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaTranscodeJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaTranscodeOperation,
    #[builder(into)]
    #[serde(rename = "QueueType", default, skip_serializing_if = "Option::is_none")]
    /// 队列类型
    pub queue_type: Option<String>,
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

impl Default for CreateMediaTranscodeJobRequest {
    fn default() -> Self {
        Self {
            tag: "Transcode".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaTranscodeOperation::default(),
            queue_type: None,
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 转码任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaTranscodeJobDetail {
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
    #[serde(rename = "SubTag", default)]
    /// 子 Tag
    pub sub_tag: Option<String>,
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
    #[serde(rename = "QueueType", default)]
    /// 队列类型
    pub queue_type: Option<String>,
    #[serde(rename = "Input", default)]
    /// 输入
    pub input: Option<MediaJobDetailInput>,
    #[serde(rename = "Operation", default)]
    /// 操作规则
    pub operation: Option<MediaTranscodeOperation>,
}

/// 提交转码任务响应 / 回调
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaTranscodeJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaTranscodeJobDetail>,
}

/// 转码任务回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaTranscodeJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaTranscodeJobDetail>,
}

/// MediaInfo 任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaInfoJobOperation {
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
}

/// 提交 MediaInfo 任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaInfoJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation", default, skip_serializing_if = "Option::is_none")]
    /// 操作规则
    pub operation: Option<MediaInfoJobOperation>,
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

impl Default for CreateMediaInfoJobRequest {
    fn default() -> Self {
        Self {
            tag: "MediaInfo".into(),
            input: MediaProcessJobInput::default(),
            operation: None,
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

impl CreateMediaInfoJobRequest {
    /// 按对象键创建
    pub fn for_object(object: impl Into<String>) -> Self {
        Self {
            tag: "MediaInfo".into(),
            input: MediaProcessJobInput {
                object: object.into(),
            },
            ..Default::default()
        }
    }
}

/// MediaInfo 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaInfoJobDetail {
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
    pub operation: Option<MediaInfoJobOperation>,
}

/// MediaInfo 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaInfoJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaInfoJobDetail>,
}

/// MediaInfo 回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaInfoJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaInfoJobDetail>,
}

/// 生成播放列表操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct GeneratePlayListOperation {
    #[serde(rename = "Transcode")]
    /// 转码参数
    pub transcode: MediaTranscodeParams,
    #[serde(rename = "Output")]
    /// 输出配置
    pub output: CiMediaOutput,
    #[builder(default)]
    #[serde(rename = "Watermark", default, skip_serializing_if = "Vec::is_empty")]
    /// 水印参数
    pub watermark: Vec<MediaWatermark>,
    #[builder(default)]
    #[serde(
        rename = "WatermarkTemplateId",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 水印模板 ID 列表
    pub watermark_template_id: Vec<String>,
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

/// 生成播放列表请求
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateGeneratePlayListJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: GeneratePlayListOperation,
    #[builder(into)]
    #[serde(rename = "QueueType", default, skip_serializing_if = "Option::is_none")]
    /// 队列类型
    pub queue_type: Option<String>,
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

impl Default for CreateGeneratePlayListJobRequest {
    fn default() -> Self {
        Self {
            tag: "GeneratePlayList".into(),
            input: MediaProcessJobInput::default(),
            operation: GeneratePlayListOperation::default(),
            queue_type: None,
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// GeneratePlayList 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct GeneratePlayListJobDetail {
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
    #[serde(rename = "Input", default)]
    /// 输入
    pub input: Option<MediaJobDetailInput>,
    #[serde(rename = "Operation", default)]
    /// 操作规则
    pub operation: Option<GeneratePlayListOperation>,
}

/// GeneratePlayList 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateGeneratePlayListJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<GeneratePlayListJobDetail>,
}

/// 转封装 / 分段参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSegmentParams {
    #[builder(into)]
    #[serde(rename = "Format", default, skip_serializing_if = "Option::is_none")]
    /// 格式
    pub format: Option<String>,
    #[builder(into)]
    #[serde(rename = "Duration", default, skip_serializing_if = "Option::is_none")]
    /// 时长
    pub duration: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "TranscodeIndex",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// transcode index
    pub transcode_index: Option<String>,
    #[serde(
        rename = "HlsEncrypt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// HLS 加密
    pub hls_encrypt: Option<MediaHlsEncrypt>,
    #[builder(into)]
    #[serde(rename = "StartTime", default, skip_serializing_if = "Option::is_none")]
    /// 开始时间
    pub start_time: Option<String>,
    #[builder(into)]
    #[serde(rename = "EndTime", default, skip_serializing_if = "Option::is_none")]
    /// 结束时间
    pub end_time: Option<String>,
    #[serde(
        rename = "AIGCMetadata",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// AIGC 元数据
    pub aigc_metadata: Option<MediaAigcMetadata>,
}

/// Segment 操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSegmentOperation {
    #[serde(rename = "Segment")]
    /// 分段参数
    pub segment: MediaSegmentParams,
    #[serde(rename = "Output")]
    /// 输出配置
    pub output: CiMediaOutput,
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

/// 提交 Segment 任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaSegmentJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaSegmentOperation,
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

impl Default for CreateMediaSegmentJobRequest {
    fn default() -> Self {
        Self {
            tag: "Segment".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaSegmentOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// Segment 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaSegmentJobDetail {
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
    pub operation: Option<MediaSegmentOperation>,
}

/// Segment 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaSegmentJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSegmentJobDetail>,
}

/// Segment 回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaSegmentJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSegmentJobDetail>,
}

/// DNA 配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaDnaConfig {
    /// `GetFingerPrint` / `FindSimilarVideo` / `DeleteFingerPrint`
    #[builder(into)]
    #[serde(rename = "RuleType")]
    pub rule_type: String,
    #[builder(into)]
    #[serde(rename = "DnaDbId")]
    /// DNA 库 ID
    pub dna_db_id: String,
    #[builder(into)]
    #[serde(rename = "VideoId", default, skip_serializing_if = "Option::is_none")]
    /// VideoId
    pub video_id: Option<String>,
}

/// DNA 操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaDnaOperation {
    #[serde(rename = "DnaConfig")]
    /// DNA 配置
    pub dna_config: MediaDnaConfig,
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    /// 透传用户信息
    pub user_data: Option<String>,
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    /// 任务优先级
    pub job_level: Option<String>,
    #[serde(rename = "DnaResult", default, skip_serializing)]
    /// DNA 结果
    pub dna_result: Option<MediaDnaResult>,
}

/// DNA 结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaDnaResult {
    #[serde(rename = "VideoId", default)]
    /// VideoId
    pub video_id: Option<String>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<i32>,
    #[serde(rename = "Detection", default)]
    /// Detection
    pub detection: Vec<MediaDnaDetection>,
}

/// DNA 相似检测项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaDnaDetection {
    #[serde(rename = "VideoId", default)]
    /// VideoId
    pub video_id: Option<String>,
    #[serde(rename = "Similar", default)]
    /// Similar
    pub similar: Option<i32>,
    #[serde(rename = "SimilarDuration", default)]
    /// SimilarDuration
    pub similar_duration: Option<i32>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<i32>,
}

/// 提交 DNA 任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaDnaJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaDnaOperation,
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

impl Default for CreateMediaDnaJobRequest {
    fn default() -> Self {
        Self {
            tag: "DNA".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaDnaOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// DNA 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaDnaJobDetail {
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
    pub operation: Option<MediaDnaOperation>,
}

/// DNA 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaDnaJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaDnaJobDetail>,
}
