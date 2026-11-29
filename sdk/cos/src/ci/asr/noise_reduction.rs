//! 音频降噪（NoiseReduction）任务 / 模板 / 回调
//!
//! 官方文档：
//! - 提交任务：
//!   - COS：<https://cloud.tencent.com/document/product/436/120980>
//!   - CI：<https://cloud.tencent.com/document/product/460/84796>
//! - 任务回调：
//!   - COS：<https://cloud.tencent.com/document/product/436/120981>
//!   - CI：<https://cloud.tencent.com/document/product/460/84957>
//! - 创建模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/120982>
//!   - CI：<https://cloud.tencent.com/document/product/460/94315>
//! - 更新模板：
//!   - COS：<https://cloud.tencent.com/document/product/436/120983>
//!   - CI：<https://cloud.tencent.com/document/product/460/94394>

use bon::Builder;

use super::super::shared::{CallBackMqConfig, CiMediaOutput};
use crate::FromHttpResponse;

/// 音频降噪参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct NoiseReductionParams {
    /// 封装格式：`mp3` / `m4a` / `wav`
    #[builder(into)]
    #[serde(rename = "Format", default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// 采样率 Hz
    #[builder(into)]
    #[serde(
        rename = "Samplerate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub samplerate: Option<String>,
}

/// 降噪任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct NoiseReductionJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 任务详情输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct NoiseReductionJobDetailInput {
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

/// 降噪任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct NoiseReductionOperation {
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
    /// 内联参数
    #[serde(
        rename = "NoiseReduction",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub noise_reduction: Option<NoiseReductionParams>,
    /// 输出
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
}

/// 提交音频降噪任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateNoiseReductionJobRequest {
    /// Tag，固定 `NoiseReduction`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 输入
    #[serde(rename = "Input")]
    pub input: NoiseReductionJobInput,
    /// 操作
    #[serde(rename = "Operation")]
    pub operation: NoiseReductionOperation,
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

impl Default for CreateNoiseReductionJobRequest {
    fn default() -> Self {
        Self {
            tag: "NoiseReduction".into(),
            input: NoiseReductionJobInput::default(),
            operation: NoiseReductionOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 降噪任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct NoiseReductionJobDetail {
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
    pub input: Option<NoiseReductionJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<NoiseReductionOperation>,
}

/// 提交音频降噪任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateNoiseReductionJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<NoiseReductionJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeNoiseReductionJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<NoiseReductionJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 音频降噪任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/120981>
/// - CI：<https://cloud.tencent.com/document/product/460/84957>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct NoiseReductionJobCallback {
    /// 事件名
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<NoiseReductionJobDetail>,
}

/// 创建 / 更新音频降噪模板
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateNoiseReductionTemplateRequest {
    /// Tag，固定 `NoiseReduction`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,
    /// 模板名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,
    /// 降噪参数
    #[serde(rename = "NoiseReduction")]
    pub noise_reduction: NoiseReductionParams,
}

impl Default for CreateNoiseReductionTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "NoiseReduction".into(),
            name: String::new(),
            noise_reduction: NoiseReductionParams::default(),
        }
    }
}

/// 音频降噪模板详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct NoiseReductionTemplateInfo {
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
    /// 降噪参数
    #[serde(rename = "NoiseReduction", default)]
    pub noise_reduction: Option<NoiseReductionParams>,
}

/// 创建 / 更新音频降噪模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateNoiseReductionTemplateResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 模板
    #[serde(rename = "Template", default)]
    pub template: Option<NoiseReductionTemplateInfo>,
}
