//! 视频拆条（SplitVideoParts）任务 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/115933> · CI <https://cloud.tencent.com/document/product/460/90888>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/121074> · CI <https://cloud.tencent.com/document/product/460/94311>

use bon::Builder;

use super::super::shared::CallBackMqConfig;
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use crate::FromHttpResponse;

/// 拆条参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSplitVideoPartsParams {
    /// `SHOTDETECT` / `SCENEDETECT`
    #[builder(into)]
    #[serde(rename = "Mode")]
    pub mode: String,
}

/// 拆条任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSplitVideoPartsOperation {
    #[serde(rename = "SplitVideoParts")]
    /// 拆条参数
    pub split_video_parts: MediaSplitVideoPartsParams,
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    /// 透传用户信息
    pub user_data: Option<String>,
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    /// 任务优先级
    pub job_level: Option<String>,
    #[serde(rename = "SplitVideoInfoResult", default, skip_serializing)]
    /// 拆条结果
    pub split_video_info_result: Option<MediaSplitVideoInfoResult>,
}

/// 提交拆条任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaSplitVideoPartsJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaSplitVideoPartsOperation,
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

impl Default for CreateMediaSplitVideoPartsJobRequest {
    fn default() -> Self {
        Self {
            tag: "SplitVideoParts".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaSplitVideoPartsOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 拆条时间段
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaSplitVideoTimeInfo {
    #[serde(rename = "Index", default)]
    /// 索引
    pub index: Option<String>,
    #[serde(rename = "PartBegin", default)]
    /// 片段开始
    pub part_begin: Option<String>,
    #[serde(rename = "PartEnd", default)]
    /// 片段结束
    pub part_end: Option<String>,
}

/// 拆条结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaSplitVideoInfoResult {
    #[serde(rename = "TimeInfo", default)]
    /// 时间段列表
    pub time_info: Vec<MediaSplitVideoTimeInfo>,
}

/// 拆条任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaSplitVideoPartsJobDetail {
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
    pub operation: Option<MediaSplitVideoPartsOperation>,
}

/// 拆条任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaSplitVideoPartsJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSplitVideoPartsJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaSplitVideoPartsJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaSplitVideoPartsJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 拆条回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaSplitVideoPartsJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSplitVideoPartsJobDetail>,
}
