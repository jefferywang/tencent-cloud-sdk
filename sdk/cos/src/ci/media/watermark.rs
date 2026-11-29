//! 视频明水印（Watermark）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/115919> · CI <https://cloud.tencent.com/document/product/460/84781>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/121046> · CI <https://cloud.tencent.com/document/product/460/84816>
//! - 创建模板：COS <https://cloud.tencent.com/document/product/436/115921> · CI <https://cloud.tencent.com/document/product/460/84725>
//! - 更新模板：COS <https://cloud.tencent.com/document/product/436/121047> · CI <https://cloud.tencent.com/document/product/460/84748>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::*;
use crate::FromHttpResponse;

/// 明水印任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaWatermarkOperation {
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
    #[serde(rename = "MediaInfo", default, skip_serializing)]
    /// 媒体信息
    pub media_info: Option<MediaInfo>,
    #[serde(rename = "MediaResult", default, skip_serializing)]
    /// 媒体结果
    pub media_result: Option<MediaResult>,
}

/// 提交明水印任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaWatermarkJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaWatermarkOperation,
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

impl Default for CreateMediaWatermarkJobRequest {
    fn default() -> Self {
        Self {
            tag: "Watermark".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaWatermarkOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 明水印任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaWatermarkJobDetail {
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
    pub operation: Option<MediaWatermarkOperation>,
}

/// 明水印任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaWatermarkJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaWatermarkJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaWatermarkJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaWatermarkJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 明水印回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaWatermarkJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaWatermarkJobDetail>,
}

/// 创建 / 更新明水印模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaWatermarkTemplateRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[builder(into)]
    #[serde(rename = "Name")]
    /// 名称
    pub name: String,
    #[serde(rename = "Watermark")]
    /// 水印参数
    pub watermark: MediaWatermark,
}

impl Default for CreateMediaWatermarkTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "Watermark".into(),
            name: String::new(),
            watermark: MediaWatermark::default(),
        }
    }
}

/// 明水印模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaWatermarkTemplateInfo {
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
    #[serde(rename = "Watermark", default)]
    /// 水印参数
    pub watermark: Option<MediaWatermark>,
}

/// 创建 / 更新明水印模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaWatermarkTemplateResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "Template", default)]
    /// 模板详情
    pub template: Option<MediaWatermarkTemplateInfo>,
}
