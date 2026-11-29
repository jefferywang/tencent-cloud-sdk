//! 视频标签（VideoTag）任务 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/115920> · CI <https://cloud.tencent.com/document/product/460/84779>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/121052> · CI <https://cloud.tencent.com/document/product/460/84814>

use bon::Builder;

use super::super::shared::CallBackMqConfig;
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use crate::FromHttpResponse;

/// 视频标签参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoTagParams {
    /// `Stream` / `ShortVideo`
    #[builder(into)]
    #[serde(rename = "Scenario")]
    pub scenario: String,
    /// ShortVideo 场景下的辅助文本
    #[builder(into)]
    #[serde(rename = "Text", default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// 视频标签任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaVideoTagOperation {
    #[serde(rename = "VideoTag")]
    /// 视频标签参数
    pub video_tag: MediaVideoTagParams,
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    /// 透传用户信息
    pub user_data: Option<String>,
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    /// 任务优先级
    pub job_level: Option<String>,
    #[serde(rename = "VideoTagResult", default, skip_serializing)]
    /// 视频标签结果
    pub video_tag_result: Option<MediaVideoTagResult>,
}

/// 提交视频标签任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaVideoTagJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaVideoTagOperation,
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

impl Default for CreateMediaVideoTagJobRequest {
    fn default() -> Self {
        Self {
            tag: "VideoTag".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaVideoTagOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 标签项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagItem {
    #[serde(rename = "Tag", default)]
    /// Tag
    pub tag: Option<String>,
    #[serde(rename = "TagCls", default)]
    /// 标签分类
    pub tag_cls: Option<String>,
    #[serde(rename = "Confidence", default)]
    /// 置信度
    pub confidence: Option<f64>,
    #[serde(rename = "Name", default)]
    /// 名称
    pub name: Option<String>,
}

/// 边界框
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagBBox {
    #[serde(rename = "X1", default)]
    /// 左上角 X
    pub x1: Option<String>,
    #[serde(rename = "Y1", default)]
    /// 左上角 Y
    pub y1: Option<String>,
    #[serde(rename = "X2", default)]
    /// 右下角 X
    pub x2: Option<String>,
    #[serde(rename = "Y2", default)]
    /// 右下角 Y
    pub y2: Option<String>,
}

/// 人物出现细节
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagDetailPerSecond {
    #[serde(rename = "TimeStamp", default)]
    /// 时间戳
    pub time_stamp: Option<String>,
    #[serde(rename = "Confidence", default)]
    /// 置信度
    pub confidence: Option<f64>,
    #[serde(rename = "BBox", default)]
    /// 边界框
    pub bbox: Vec<MediaVideoTagBBox>,
}

/// 人物标签
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagPerson {
    #[serde(rename = "Name", default)]
    /// 名称
    pub name: Option<String>,
    #[serde(rename = "Confidence", default)]
    /// 置信度
    pub confidence: Option<f64>,
    #[serde(rename = "Count", default)]
    /// 数量
    pub count: Option<String>,
    #[serde(rename = "DetailPerSecond", default)]
    /// 逐秒细节
    pub detail_per_second: Vec<MediaVideoTagDetailPerSecond>,
}

/// 场景 / 动作片段标签
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagSegment {
    #[serde(rename = "Tags", default)]
    /// 标签列表
    pub tags: Vec<MediaVideoTagItem>,
    #[serde(rename = "StartTime", default)]
    /// 开始时间
    pub start_time: Option<String>,
    #[serde(rename = "EndTime", default)]
    /// 结束时间
    pub end_time: Option<String>,
    #[serde(rename = "StartIndex", default)]
    /// 起始帧
    pub start_index: Option<String>,
    #[serde(rename = "EndIndex", default)]
    /// 结束帧
    pub end_index: Option<String>,
    #[serde(rename = "ClipFrameResult", default)]
    /// 单帧识别结果
    pub clip_frame_result: Vec<String>,
}

/// 物体标签
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagObject {
    #[serde(rename = "Name", default)]
    /// 名称
    pub name: Option<String>,
    #[serde(rename = "Confidence", default)]
    /// 置信度
    pub confidence: Option<f64>,
    #[serde(rename = "BBox", default)]
    /// 边界框
    pub bbox: Vec<MediaVideoTagBBox>,
}

/// 物体标签时间点
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagObjectFrame {
    #[serde(rename = "Objects", default)]
    /// 物体列表
    pub objects: Vec<MediaVideoTagObject>,
    #[serde(rename = "TimeStamp", default)]
    /// 时间戳
    pub time_stamp: Option<String>,
}

/// Stream 场景数据内容
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagStreamDataInner {
    #[serde(rename = "Tags", default)]
    /// 标签列表
    pub tags: Vec<MediaVideoTagItem>,
    #[serde(rename = "PersonTags", default)]
    /// 人物标签
    pub person_tags: Vec<MediaVideoTagPerson>,
    #[serde(rename = "PlaceTags", default)]
    /// 场景标签
    pub place_tags: Vec<MediaVideoTagSegment>,
    #[serde(rename = "ActionTags", default)]
    /// 动作标签
    pub action_tags: Vec<MediaVideoTagSegment>,
    #[serde(rename = "ObjectTags", default)]
    /// 物体标签
    pub object_tags: Vec<MediaVideoTagObjectFrame>,
}

/// Stream 场景结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagStreamData {
    #[serde(rename = "Data", default)]
    /// 结果数据
    pub data: Option<MediaVideoTagStreamDataInner>,
    #[serde(rename = "SubErrCode", default)]
    /// 算法状态码
    pub sub_err_code: Option<String>,
    #[serde(rename = "SubErrMsg", default)]
    /// 算法错误描述
    pub sub_err_msg: Option<String>,
}

/// 视频标签分析结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaVideoTagResult {
    #[serde(rename = "StreamData", default)]
    /// Stream 场景结果
    pub stream_data: Option<MediaVideoTagStreamData>,
}

/// 视频标签任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaVideoTagJobDetail {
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
    pub operation: Option<MediaVideoTagOperation>,
}

/// 视频标签任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaVideoTagJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaVideoTagJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaVideoTagJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaVideoTagJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 视频标签回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaVideoTagJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaVideoTagJobDetail>,
}
