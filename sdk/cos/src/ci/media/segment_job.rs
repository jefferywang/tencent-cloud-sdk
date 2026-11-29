//! 转封装 / 分段异步任务（Segment）
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/120954> · CI <https://cloud.tencent.com/document/product/460/84789>
//! - 任务回调：CI <https://cloud.tencent.com/document/product/460/84946>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::{MediaHlsEncrypt, MediaInfo, MediaResult};
use crate::FromHttpResponse;
use crate::ci::MediaAigcMetadata;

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

/// 查询 Segment 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaSegmentJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSegmentJobDetail>,
    #[serde(rename = "NonExistJobIds", default)]
    /// 不存在的任务 ID
    pub non_exist_job_ids: Option<String>,
}
