//! 音视频截帧（Snapshot）任务 / 模板 / 回调 / 同步接口
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/121036> · CI <https://cloud.tencent.com/document/product/460/84780>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/121037> · CI <https://cloud.tencent.com/document/product/460/84815>
//! - 创建模板：COS <https://cloud.tencent.com/document/product/436/121038> · CI <https://cloud.tencent.com/document/product/460/84727>
//! - 更新模板：COS <https://cloud.tencent.com/document/product/436/121039> · CI <https://cloud.tencent.com/document/product/460/84749>
//! - 同步截帧：COS <https://cloud.tencent.com/document/product/436/121040> · CI <https://cloud.tencent.com/document/product/460/49283>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::*;
use crate::FromHttpResponse;
use crate::object::ObjectGetResponse;

/// 雪碧图配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSpriteSnapshotConfig {
    #[builder(into)]
    #[serde(rename = "CellWidth", default, skip_serializing_if = "Option::is_none")]
    /// 单格宽度
    pub cell_width: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "CellHeight",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 单格高度
    pub cell_height: Option<String>,
    #[builder(into)]
    #[serde(rename = "Padding", default, skip_serializing_if = "Option::is_none")]
    /// 内边距
    pub padding: Option<String>,
    #[builder(into)]
    #[serde(rename = "Margin", default, skip_serializing_if = "Option::is_none")]
    /// 外边距
    pub margin: Option<String>,
    #[builder(into)]
    #[serde(rename = "Color", default, skip_serializing_if = "Option::is_none")]
    /// 颜色
    pub color: Option<String>,
    #[builder(into)]
    #[serde(rename = "Columns", default, skip_serializing_if = "Option::is_none")]
    /// 列数
    pub columns: Option<String>,
    #[builder(into)]
    #[serde(rename = "Lines", default, skip_serializing_if = "Option::is_none")]
    /// 行数
    pub lines: Option<String>,
    #[builder(into)]
    #[serde(rename = "Scale", default, skip_serializing_if = "Option::is_none")]
    /// 缩放
    pub scale: Option<String>,
}

/// 截帧参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSnapshotParams {
    /// `Average` / `Interval` / `KeyFrame` / `Sprite` / `First` / `Last` / `Custom`
    #[builder(into)]
    #[serde(rename = "Mode")]
    pub mode: String,
    #[builder(into)]
    #[serde(rename = "Start", default, skip_serializing_if = "Option::is_none")]
    /// 开始时间
    pub start: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "TimeInterval",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 时间区间
    pub time_interval: Option<String>,
    #[builder(into)]
    #[serde(rename = "Count", default, skip_serializing_if = "Option::is_none")]
    /// 数量
    pub count: Option<String>,
    #[builder(into)]
    #[serde(rename = "Width", default, skip_serializing_if = "Option::is_none")]
    /// 宽度
    pub width: Option<String>,
    #[builder(into)]
    #[serde(rename = "Height", default, skip_serializing_if = "Option::is_none")]
    /// 高度
    pub height: Option<String>,
    #[builder(into)]
    #[serde(rename = "CIParam", default, skip_serializing_if = "Option::is_none")]
    /// CI 处理参数
    pub ci_param: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "IsCheckBlack",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否检测黑屏
    pub is_check_black: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "BlackLevel",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 黑屏阈值
    pub black_level: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "PixelBlackThreshold",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 黑像素阈值
    pub pixel_black_threshold: Option<String>,
    #[builder(into)]
    #[serde(
        rename = "SnapshotOutMode",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 截帧输出模式
    pub snapshot_out_mode: Option<String>,
    #[serde(
        rename = "SpriteSnapshotConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 雪碧图配置
    pub sprite_snapshot_config: Option<MediaSpriteSnapshotConfig>,
}

/// 截帧任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSnapshotOperation {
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
    #[serde(rename = "Snapshot", default, skip_serializing_if = "Option::is_none")]
    /// 截帧参数
    pub snapshot: Option<MediaSnapshotParams>,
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
    #[serde(rename = "MediaResult", default, skip_serializing)]
    /// 媒体结果
    pub media_result: Option<MediaResult>,
}

/// 提交截帧任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaSnapshotJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaSnapshotOperation,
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

impl Default for CreateMediaSnapshotJobRequest {
    fn default() -> Self {
        Self {
            tag: "Snapshot".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaSnapshotOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 截帧任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaSnapshotJobDetail {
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
    pub operation: Option<MediaSnapshotOperation>,
}

/// 截帧任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaSnapshotJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSnapshotJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaSnapshotJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaSnapshotJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 截帧任务回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaSnapshotJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSnapshotJobDetail>,
}

/// 创建 / 更新截帧模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaSnapshotTemplateRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[builder(into)]
    #[serde(rename = "Name")]
    /// 名称
    pub name: String,
    #[serde(rename = "Snapshot")]
    /// 截帧参数
    pub snapshot: MediaSnapshotParams,
}

impl Default for CreateMediaSnapshotTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "Snapshot".into(),
            name: String::new(),
            snapshot: MediaSnapshotParams::default(),
        }
    }
}

/// 截帧模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaSnapshotTemplateInfo {
    #[serde(rename = "TemplateId", default)]
    /// 模板 ID
    pub template_id: Option<String>,
    #[serde(rename = "Name", default)]
    /// 名称
    pub name: Option<String>,
    #[serde(rename = "BucketId", default)]
    /// 所属存储桶
    pub bucket_id: Option<String>,
    #[serde(rename = "Category", default)]
    /// 模板属性（Custom / Official）
    pub category: Option<String>,
    #[serde(rename = "Tag", default)]
    /// Tag
    pub tag: Option<String>,
    #[serde(rename = "UpdateTime", default)]
    /// 更新时间
    pub update_time: Option<String>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
    #[serde(rename = "Snapshot", default)]
    /// 截帧参数
    pub snapshot: Option<MediaSnapshotParams>,
}

/// 创建 / 更新截帧模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaSnapshotTemplateResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "Template", default)]
    /// 模板详情
    pub template: Option<MediaSnapshotTemplateInfo>,
}

/// 同步截帧选项（`ci-process=snapshot`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct GetSnapshotOptions {
    /// 截图时间点，单位秒
    #[cos(query = "time")]
    pub time: f64,
    /// 截图宽，单位像素
    #[cos(query = "width")]
    pub width: Option<u32>,
    /// 截图高，单位像素
    #[cos(query = "height")]
    pub height: Option<u32>,
    /// `jpg` / `png`
    #[builder(into)]
    #[cos(query = "format")]
    pub format: Option<String>,
    /// `keyframe` / `exactframe`
    #[builder(into)]
    #[cos(query = "mode")]
    pub mode: Option<String>,
    /// `0` / `1`（自适应旋转）
    #[builder(into)]
    #[cos(query = "rotate")]
    pub rotate: Option<String>,
}

/// 同步截帧响应（图片二进制）
pub type GetSnapshotResponse = ObjectGetResponse;
