//! MediaInfo / GeneratePlayList 异步任务
//!
//! 官方文档：
//! - MediaInfo：COS <https://cloud.tencent.com/document/product/436/115305> · CI <https://cloud.tencent.com/document/product/460/84776>
//! - MediaInfo 回调：CI <https://cloud.tencent.com/document/product/460/84811>
//! - GeneratePlayList：COS <https://cloud.tencent.com/document/product/436/119468> · CI <https://cloud.tencent.com/document/product/460/106683>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::*;
use crate::FromHttpResponse;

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

/// 查询 MediaInfo 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaInfoJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaInfoJobDetail>,
    #[serde(rename = "NonExistJobIds", default)]
    /// 不存在的任务 ID
    pub non_exist_job_ids: Option<String>,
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

/// 查询 GeneratePlayList 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeGeneratePlayListJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<GeneratePlayListJobDetail>,
    #[serde(rename = "NonExistJobIds", default)]
    /// 不存在的任务 ID
    pub non_exist_job_ids: Option<String>,
}
