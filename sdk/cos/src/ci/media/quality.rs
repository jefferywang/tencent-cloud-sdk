//! 视频质量分析（QualityEstimate）任务 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/115922> · CI <https://cloud.tencent.com/document/product/460/84783>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/121054> · CI <https://cloud.tencent.com/document/product/460/84818>

use bon::Builder;

use super::super::shared::CallBackMqConfig;
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::MediaInfo;
use crate::FromHttpResponse;

/// 质量评分配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaQualityEstimateConfig {
    /// 旋转角度：`0` / `90` / `180` / `270`
    #[builder(into)]
    #[serde(rename = "Rotate", default, skip_serializing_if = "Option::is_none")]
    pub rotate: Option<String>,
    /// `general` / `vqaPlus`
    #[builder(into)]
    #[serde(rename = "Mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

/// 质量分析任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaQualityEstimateOperation {
    #[serde(
        rename = "QualityEstimateConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 质量分析配置
    pub quality_estimate_config: Option<MediaQualityEstimateConfig>,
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
    #[serde(rename = "QualityEstimate", default, skip_serializing)]
    /// 质量分析结果
    pub quality_estimate: Option<MediaQualityEstimateResult>,
}

/// 提交质量分析任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaQualityEstimateJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation", default, skip_serializing_if = "Option::is_none")]
    /// 操作规则
    pub operation: Option<MediaQualityEstimateOperation>,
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

impl Default for CreateMediaQualityEstimateJobRequest {
    fn default() -> Self {
        Self {
            tag: "QualityEstimate".into(),
            input: MediaProcessJobInput::default(),
            operation: None,
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 异常项明细
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaQualityEstimateItem {
    #[serde(rename = "Confidence", default)]
    /// 置信度
    pub confidence: Option<i32>,
    #[serde(rename = "StartTimeOffset", default)]
    /// 起始时间偏移（秒）
    pub start_time_offset: Option<f64>,
    #[serde(rename = "EndTimeOffset", default)]
    /// 结束时间偏移（秒）
    pub end_time_offset: Option<f64>,
    #[serde(rename = "AreaCoordSet", default)]
    /// 区域坐标
    pub area_coord_set: Vec<i32>,
}

/// 详细分析结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaQualityEstimateDetailed {
    #[serde(rename = "Type", default)]
    /// 类型
    pub r#type: Option<String>,
    #[serde(rename = "Items", default)]
    /// 明细列表
    pub items: Vec<MediaQualityEstimateItem>,
}

/// vqaPlus 结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVqaPlusResult {
    #[serde(rename = "NoAudio", default)]
    /// 是否无音频
    pub no_audio: Option<bool>,
    #[serde(rename = "NoVideo", default)]
    /// 是否无视频
    pub no_video: Option<bool>,
    #[serde(rename = "DetailedResult", default)]
    /// 详细分析结果
    pub detailed_result: Vec<MediaQualityEstimateDetailed>,
}

/// 质量分析结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaQualityEstimateResult {
    #[serde(rename = "Score", default)]
    /// 得分
    pub score: Option<String>,
    #[serde(rename = "VqaPlusResult", default)]
    /// vqaPlus 详细结果
    pub vqa_plus_result: Option<MediaVqaPlusResult>,
}

/// 质量分析任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaQualityEstimateJobDetail {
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
    pub operation: Option<MediaQualityEstimateOperation>,
}

/// 质量分析任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaQualityEstimateJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaQualityEstimateJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaQualityEstimateJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaQualityEstimateJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 质量分析回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaQualityEstimateJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaQualityEstimateJobDetail>,
}
