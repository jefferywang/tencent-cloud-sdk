//! 视频人像抠图（SegmentVideoBody）任务 / 回调
//!
//! 官方文档：
//! - 提交任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/121133>
//!   - CI：<https://cloud.tencent.com/document/product/460/83973>
//! - 任务回调：
//!   - COS：<https://cloud.tencent.com/document/product/436/121134>
//!   - CI：<https://cloud.tencent.com/document/product/460/84954>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use crate::FromHttpResponse;
use crate::ci::{MediaInfo, MediaResult};

/// 视频人像抠图参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct SegmentVideoBodyParams {
    /// `Mask` / `Foreground` / `Combination`
    #[builder(into)]
    #[serde(rename = "Mode", default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// `HumanSeg` / `GreenScreenSeg` / `SolidColorSeg`
    #[builder(into)]
    #[serde(
        rename = "SegmentType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub segment_type: Option<String>,
    /// Foreground 背景红
    #[builder(into)]
    #[serde(
        rename = "BackgroundRed",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub background_red: Option<String>,
    /// Foreground 背景绿
    #[builder(into)]
    #[serde(
        rename = "BackgroundGreen",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub background_green: Option<String>,
    /// Foreground 背景蓝
    #[builder(into)]
    #[serde(
        rename = "BackgroundBlue",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub background_blue: Option<String>,
    /// Combination 背景图
    #[builder(into)]
    #[serde(
        rename = "BackgroundLogoUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub background_logo_url: Option<String>,
    /// 边缘阈值
    #[builder(into)]
    #[serde(
        rename = "BinaryThreshold",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub binary_threshold: Option<String>,
    /// 纯色抠图红
    #[builder(into)]
    #[serde(rename = "RemoveRed", default, skip_serializing_if = "Option::is_none")]
    pub remove_red: Option<String>,
    /// 纯色抠图绿
    #[builder(into)]
    #[serde(
        rename = "RemoveGreen",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub remove_green: Option<String>,
    /// 纯色抠图蓝
    #[builder(into)]
    #[serde(
        rename = "RemoveBlue",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub remove_blue: Option<String>,
}

/// 任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct SegmentVideoBodyJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 任务详情输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct SegmentVideoBodyJobDetailInput {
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

/// 任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct SegmentVideoBodyOperation {
    /// 抠图配置
    #[serde(
        rename = "SegmentVideoBody",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub segment_video_body: Option<SegmentVideoBodyParams>,
    /// 输出配置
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
    /// 媒体信息（响应）
    #[serde(rename = "MediaInfo", default, skip_serializing)]
    pub media_info: Option<MediaInfo>,
    /// 媒体结果（响应）
    #[serde(rename = "MediaResult", default, skip_serializing)]
    pub media_result: Option<MediaResult>,
}

/// 提交视频人像抠图任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateSegmentVideoBodyJobRequest {
    /// Tag，固定 `SegmentVideoBody`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: SegmentVideoBodyJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: SegmentVideoBodyOperation,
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

impl Default for CreateSegmentVideoBodyJobRequest {
    fn default() -> Self {
        Self {
            tag: "SegmentVideoBody".into(),
            input: SegmentVideoBodyJobInput::default(),
            operation: SegmentVideoBodyOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct SegmentVideoBodyJobDetail {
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
    pub input: Option<SegmentVideoBodyJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<SegmentVideoBodyOperation>,
}

/// 提交任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateSegmentVideoBodyJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<SegmentVideoBodyJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeSegmentVideoBodyJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<SegmentVideoBodyJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/121134>
/// - CI：<https://cloud.tencent.com/document/product/460/84954>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct SegmentVideoBodyJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<SegmentVideoBodyJobDetail>,
}
