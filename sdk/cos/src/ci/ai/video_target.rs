//! 视频目标检测（VideoTargetRec）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/121128>
//!   - CI：<https://cloud.tencent.com/document/product/460/84801>
//! - 任务回调：
//!   - COS：<https://cloud.tencent.com/document/product/436/121129>
//!   - CI：<https://cloud.tencent.com/document/product/460/84953>
//! - 创建模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/121130>
//!   - CI：<https://cloud.tencent.com/document/product/460/84736>
//! - 更新模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/121131>
//!   - CI：<https://cloud.tencent.com/document/product/460/84760>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use crate::FromHttpResponse;

/// 检测后处理转码参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct VideoTargetRecTransTpl {
    /// 封装格式
    #[serde(rename = "Container")]
    pub container: crate::ci::MediaContainer,
    /// 编码：`H.264` / `H.265`
    #[builder(into)]
    #[serde(rename = "Codec", default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    /// 码率 Kbps
    #[builder(into)]
    #[serde(rename = "Bitrate", default, skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<String>,
    /// CRF
    #[builder(into)]
    #[serde(rename = "Crf", default, skip_serializing_if = "Option::is_none")]
    pub crf: Option<String>,
    /// 宽
    #[builder(into)]
    #[serde(rename = "Width", default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
    /// 高
    #[builder(into)]
    #[serde(rename = "Height", default, skip_serializing_if = "Option::is_none")]
    pub height: Option<String>,
    /// 帧率
    #[builder(into)]
    #[serde(rename = "Fps", default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<String>,
}

/// 视频目标检测参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct VideoTargetRecParams {
    /// 是否开启人体检测
    #[builder(into)]
    #[serde(rename = "Body", default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// 是否开启宠物检测
    #[builder(into)]
    #[serde(rename = "Pet", default, skip_serializing_if = "Option::is_none")]
    pub pet: Option<String>,
    /// 是否开启车辆检测
    #[builder(into)]
    #[serde(rename = "Car", default, skip_serializing_if = "Option::is_none")]
    pub car: Option<String>,
    /// 是否开启车牌检测
    #[builder(into)]
    #[serde(rename = "Plate", default, skip_serializing_if = "Option::is_none")]
    pub plate: Option<String>,
    /// 是否开启人脸检测
    #[builder(into)]
    #[serde(rename = "Face", default, skip_serializing_if = "Option::is_none")]
    pub face: Option<String>,
    /// 检测频率 \[0,30\]
    #[builder(into)]
    #[serde(
        rename = "SnapshotFreq",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub snapshot_freq: Option<String>,
    /// 处理方式，如 `Mosaic`
    #[builder(into)]
    #[serde(
        rename = "ProcessType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub process_type: Option<String>,
    /// 识别后处理参数
    #[serde(rename = "TransTpl", default, skip_serializing_if = "Option::is_none")]
    pub trans_tpl: Option<VideoTargetRecTransTpl>,
}

/// 目标框位置
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct VideoTargetRecLocation {
    /// X
    #[serde(rename = "X", default)]
    pub x: Option<String>,
    /// Y
    #[serde(rename = "Y", default)]
    pub y: Option<String>,
    /// 高
    #[serde(rename = "Height", default)]
    pub height: Option<String>,
    /// 宽
    #[serde(rename = "Width", default)]
    pub width: Option<String>,
}

/// 单个识别目标
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct VideoTargetRecObjectInfo {
    /// 识别类型
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 置信度 0–100
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
    /// 坐标
    #[serde(rename = "Location", default)]
    pub location: Option<VideoTargetRecLocation>,
}

/// 某一时刻的识别帧
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct VideoTargetRecFrame {
    /// 时间点（秒）
    #[serde(rename = "Time", default)]
    pub time: Option<String>,
    /// 截图 URL
    #[serde(rename = "Url", default)]
    pub url: Option<String>,
    /// 人体识别
    #[serde(rename = "BodyInfo", default)]
    pub body_info: Vec<VideoTargetRecObjectInfo>,
    /// 宠物识别
    #[serde(rename = "PetInfo", default)]
    pub pet_info: Vec<VideoTargetRecObjectInfo>,
    /// 车辆识别
    #[serde(rename = "CarInfo", default)]
    pub car_info: Vec<VideoTargetRecObjectInfo>,
}

/// 视频目标检测结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct VideoTargetRecResult {
    /// 人体识别结果
    #[serde(rename = "BodyRecognition", default)]
    pub body_recognition: Vec<VideoTargetRecFrame>,
    /// 宠物识别结果
    #[serde(rename = "PetRecognition", default)]
    pub pet_recognition: Vec<VideoTargetRecFrame>,
    /// 车辆识别结果
    #[serde(rename = "CarRecognition", default)]
    pub car_recognition: Vec<VideoTargetRecFrame>,
    /// 视频时长（毫秒等）
    #[serde(rename = "Duration", default)]
    pub duration: Option<String>,
}

/// 任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct VideoTargetRecJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 任务详情输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct VideoTargetRecJobDetailInput {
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
pub struct VideoTargetRecOperation {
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
    /// 内联检测参数
    #[serde(
        rename = "VideoTargetRec",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub video_target_rec: Option<VideoTargetRecParams>,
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
    /// 截图输出前缀
    #[builder(into)]
    #[serde(
        rename = "SnapshotPrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub snapshot_prefix: Option<String>,
    /// 检测结果（响应）
    #[serde(rename = "VideoTargetRecResult", default, skip_serializing)]
    pub video_target_rec_result: Option<VideoTargetRecResult>,
}

/// 提交视频目标检测任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateVideoTargetRecJobRequest {
    /// Tag，固定 `VideoTargetRec`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: VideoTargetRecJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: VideoTargetRecOperation,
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

impl Default for CreateVideoTargetRecJobRequest {
    fn default() -> Self {
        Self {
            tag: "VideoTargetRec".into(),
            input: VideoTargetRecJobInput::default(),
            operation: VideoTargetRecOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct VideoTargetRecJobDetail {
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
    pub input: Option<VideoTargetRecJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<VideoTargetRecOperation>,
}

/// 提交任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateVideoTargetRecJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<VideoTargetRecJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeVideoTargetRecJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<VideoTargetRecJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/121129>
/// - CI：<https://cloud.tencent.com/document/product/460/84953>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct VideoTargetRecJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<VideoTargetRecJobDetail>,
}

/// 创建 / 更新模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateVideoTargetRecTemplateRequest {
    /// Tag，固定 `VideoTargetRec`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 模板名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,
    /// 检测参数
    #[serde(rename = "VideoTargetRec")]
    pub video_target_rec: VideoTargetRecParams,
}

impl Default for CreateVideoTargetRecTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "VideoTargetRec".into(),
            name: String::new(),
            video_target_rec: VideoTargetRecParams::default(),
        }
    }
}

/// 模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct VideoTargetRecTemplateInfo {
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
    /// 检测参数
    #[serde(rename = "VideoTargetRec", default)]
    pub video_target_rec: Option<VideoTargetRecParams>,
}

/// 创建 / 更新模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateVideoTargetRecTemplateResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 模板
    #[serde(rename = "Template", default)]
    pub template: Option<VideoTargetRecTemplateInfo>,
}
