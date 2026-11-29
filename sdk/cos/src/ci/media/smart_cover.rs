//! 智能封面（SmartCover）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/115944> · CI <https://cloud.tencent.com/document/product/460/84791>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/121076> · CI <https://cloud.tencent.com/document/product/460/84948>
//! - 创建模板：COS <https://cloud.tencent.com/document/product/436/121077> · CI <https://cloud.tencent.com/document/product/460/84734>
//! - 更新模板：COS <https://cloud.tencent.com/document/product/436/121078> · CI <https://cloud.tencent.com/document/product/460/84755>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use super::params::*;
use crate::FromHttpResponse;

/// 智能封面参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSmartCoverParams {
    /// `jpg` / `png` / `webp`
    #[builder(into)]
    #[serde(rename = "Format", default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[builder(into)]
    #[serde(rename = "Width", default, skip_serializing_if = "Option::is_none")]
    /// 宽度
    pub width: Option<String>,
    #[builder(into)]
    #[serde(rename = "Height", default, skip_serializing_if = "Option::is_none")]
    /// 高度
    pub height: Option<String>,
    #[builder(into)]
    #[serde(rename = "Count", default, skip_serializing_if = "Option::is_none")]
    /// 数量
    pub count: Option<String>,
    /// 是否去重
    #[builder(into)]
    #[serde(
        rename = "DeleteDuplicates",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub delete_duplicates: Option<String>,
}

/// 智能封面任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaSmartCoverOperation {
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
    #[serde(
        rename = "SmartCover",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 智能封面参数
    pub smart_cover: Option<MediaSmartCoverParams>,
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

/// 提交智能封面任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaSmartCoverJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaSmartCoverOperation,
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

impl Default for CreateMediaSmartCoverJobRequest {
    fn default() -> Self {
        Self {
            tag: "SmartCover".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaSmartCoverOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 智能封面任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaSmartCoverJobDetail {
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
    pub operation: Option<MediaSmartCoverOperation>,
}

/// 智能封面任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaSmartCoverJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSmartCoverJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaSmartCoverJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<MediaSmartCoverJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 智能封面回调
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct MediaSmartCoverJobCallback {
    #[serde(rename = "EventName", default)]
    /// 事件名称
    pub event_name: Option<String>,
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaSmartCoverJobDetail>,
}

/// 创建 / 更新智能封面模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaSmartCoverTemplateRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[builder(into)]
    #[serde(rename = "Name")]
    /// 名称
    pub name: String,
    #[serde(rename = "SmartCover")]
    /// 智能封面参数
    pub smart_cover: MediaSmartCoverParams,
}

impl Default for CreateMediaSmartCoverTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "SmartCover".into(),
            name: String::new(),
            smart_cover: MediaSmartCoverParams::default(),
        }
    }
}

/// 智能封面模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaSmartCoverTemplateInfo {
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
    #[serde(rename = "SmartCover", default)]
    /// 智能封面参数
    pub smart_cover: Option<MediaSmartCoverParams>,
}

/// 创建 / 更新智能封面模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaSmartCoverTemplateResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "Template", default)]
    /// 模板详情
    pub template: Option<MediaSmartCoverTemplateInfo>,
}
