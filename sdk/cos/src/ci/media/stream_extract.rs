//! 音视频流分离异步任务（StreamExtract）
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/120956> · CI <https://cloud.tencent.com/document/product/460/84787>
//! - 任务回调：CI <https://cloud.tencent.com/document/product/460/84822>

use bon::Builder;

use super::super::shared::CallBackMqConfig;
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::MediaResult;
use crate::FromHttpResponse;

/// 单路流输出（`Output.StreamExtract`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaStreamExtractItem {
    #[builder(into)]
    #[serde(rename = "Index")]
    /// 流编号（对应媒体信息 `Stream.Video/Audio.Index`）
    pub index: String,
    #[builder(into)]
    #[serde(rename = "Object")]
    /// 输出对象键
    pub object: String,
}

/// 流分离输出配置（`BucketId` 与常见 `Bucket` 字段名不同）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaStreamExtractOutput {
    #[builder(into)]
    #[serde(rename = "Region", default, skip_serializing_if = "Option::is_none")]
    /// 输出存储桶地域
    pub region: Option<String>,
    #[builder(into)]
    #[serde(rename = "BucketId", default, skip_serializing_if = "Option::is_none")]
    /// 输出存储桶
    pub bucket_id: Option<String>,
    #[builder(into)]
    #[serde(rename = "Object", default, skip_serializing_if = "Option::is_none")]
    /// 输出对象键（可选）
    pub object: Option<String>,
    #[builder(default)]
    #[serde(
        rename = "StreamExtract",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 待分离的流列表
    pub stream_extract: Vec<MediaStreamExtractItem>,
}

/// StreamExtract 操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaStreamExtractOperation {
    #[serde(rename = "Output")]
    /// 输出配置
    pub output: MediaStreamExtractOutput,
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    /// 透传用户信息
    pub user_data: Option<String>,
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    /// 任务优先级
    pub job_level: Option<String>,
    #[serde(rename = "MediaResult", default, skip_serializing)]
    /// 媒体结果
    pub media_result: Option<MediaResult>,
}

/// 提交流分离任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaStreamExtractJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaStreamExtractOperation,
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

impl Default for CreateMediaStreamExtractJobRequest {
    fn default() -> Self {
        Self {
            tag: "StreamExtract".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaStreamExtractOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// StreamExtract 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaStreamExtractJobDetail {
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
    pub operation: Option<MediaStreamExtractOperation>,
}

/// StreamExtract 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaStreamExtractJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaStreamExtractJobDetail>,
}

/// StreamExtract 回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaStreamExtractJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaStreamExtractJobDetail>,
}

/// 查询 StreamExtract 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaStreamExtractJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaStreamExtractJobDetail>,
    #[serde(rename = "NonExistJobIds", default)]
    /// 不存在的任务 ID
    pub non_exist_job_ids: Option<String>,
}
