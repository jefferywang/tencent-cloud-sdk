//! 图片处理（异步）：PicBucket / 模板 / 任务 / 队列
//!
//! 官方文档：
//! - 开通服务：COS <https://cloud.tencent.com/document/product/436/115291> · CI <https://cloud.tencent.com/document/product/460/95749>
//! - 查询服务：COS <https://cloud.tencent.com/document/product/436/115292> · CI <https://cloud.tencent.com/document/product/460/95750>
//! - 关闭服务：COS <https://cloud.tencent.com/document/product/436/115293> · CI <https://cloud.tencent.com/document/product/460/95751>
//! - 查询队列：COS <https://cloud.tencent.com/document/product/436/115294> · CI <https://cloud.tencent.com/document/product/460/79395>
//! - 更新队列：COS <https://cloud.tencent.com/document/product/436/115295> · CI <https://cloud.tencent.com/document/product/460/79396>
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/119455> · CI <https://cloud.tencent.com/document/product/460/84793>
//! - 任务回调：COS <https://cloud.tencent.com/document/product/436/119456> · CI <https://cloud.tencent.com/document/product/460/84950>
//! - 创建模板：COS <https://cloud.tencent.com/document/product/436/119457> · CI <https://cloud.tencent.com/document/product/460/84735>
//! - 更新模板：COS <https://cloud.tencent.com/document/product/436/119458> · CI <https://cloud.tencent.com/document/product/460/84756>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::super::shared::{CallBackMqConfig, CiMediaOutput, NotifyConfig};
use super::pic_ops::ImageProcessResult;
use crate::FromHttpResponse;

/// 图片处理参数（模板 / 任务共用）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct PicProcessParams {
    /// 是否返回原图信息：`true` / `false`
    #[builder(into)]
    #[serde(rename = "IsPicInfo", default, skip_serializing_if = "Option::is_none")]
    pub is_pic_info: Option<String>,

    /// 处理规则，如 `imageMogr2/rotate/90`
    #[builder(into)]
    #[serde(rename = "ProcessRule")]
    pub process_rule: String,
}

/// PicBucket 信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct PicBucketInfo {
    /// 桶 ID
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 创建时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
}

/// 开通图片异步处理响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreatePicProcessBucketResult {
    /// RequestId
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 桶信息
    #[serde(rename = "PicBucket", default)]
    pub pic_bucket: Option<PicBucketInfo>,
}

/// 查询 PicBucket 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribePicProcessBucketsOptions {
    /// 地域，逗号分隔
    #[builder(into)]
    #[cos(query = "regions")]
    pub regions: Option<String>,

    /// 精确桶名，逗号分隔
    #[builder(into)]
    #[cos(query = "bucketNames")]
    pub bucket_names: Option<String>,

    /// 桶名前缀
    #[builder(into)]
    #[cos(query = "bucketName")]
    pub bucket_name: Option<String>,

    /// 页码
    #[cos(query = "pageNumber")]
    pub page_number: Option<i32>,

    /// 每页数量
    #[cos(query = "pageSize")]
    pub page_size: Option<i32>,
}

/// 查询 PicBucket 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribePicProcessBucketsResult {
    /// RequestId
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 总数
    #[serde(rename = "TotalCount", default)]
    pub total_count: Option<i32>,
    /// 页码
    #[serde(rename = "PageNumber", default)]
    pub page_number: Option<i32>,
    /// 每页数量
    #[serde(rename = "PageSize", default)]
    pub page_size: Option<i32>,
    /// 列表
    #[serde(rename = "PicBucketList", default)]
    pub pic_bucket_list: Vec<PicBucketInfo>,
}

/// 关闭图片异步处理响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DeletePicProcessBucketResult {
    /// RequestId
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 桶名
    #[serde(rename = "BucketName", default)]
    pub bucket_name: Option<String>,
}

/// 创建 / 更新图片处理模板请求
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreatePicProcessTemplateRequest {
    /// 固定 `PicProcess`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,

    /// 模板名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,

    /// 处理参数
    #[serde(rename = "PicProcess")]
    pub pic_process: PicProcessParams,
}

impl Default for CreatePicProcessTemplateRequest {
    fn default() -> Self {
        Self {
            tag: "PicProcess".into(),
            name: String::new(),
            pic_process: PicProcessParams::default(),
        }
    }
}

impl CreatePicProcessTemplateRequest {
    /// 便捷构造（Tag 固定为 `PicProcess`）
    pub fn new(name: impl Into<String>, process_rule: impl Into<String>) -> Self {
        Self {
            tag: "PicProcess".into(),
            name: name.into(),
            pic_process: PicProcessParams {
                is_pic_info: None,
                process_rule: process_rule.into(),
            },
        }
    }
}

/// 图片处理模板详情
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct PicProcessTemplate {
    /// 模板 ID
    #[serde(rename = "TemplateId", default)]
    pub template_id: Option<String>,
    /// 名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 桶 ID
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// `Custom` / `Official`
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
    /// 处理参数
    #[serde(rename = "PicProcess", default)]
    pub pic_process: Option<PicProcessParams>,
}

/// 创建 / 更新模板响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreatePicProcessTemplateResult {
    /// RequestId
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 模板
    #[serde(rename = "Template", default)]
    pub template: Option<PicProcessTemplate>,
}

/// 提交图片处理任务请求
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreatePicProcessJobRequest {
    /// 固定 `PicProcess`
    #[builder(into)]
    #[serde(rename = "Tag")]
    pub tag: String,

    /// 输入
    #[serde(rename = "Input")]
    pub input: PicProcessJobInput,

    /// 操作
    #[serde(rename = "Operation")]
    pub operation: PicProcessJobOperation,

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

    /// TDMQ 配置
    #[serde(
        rename = "CallBackMqConfig",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub call_back_mq_config: Option<CallBackMqConfig>,
}

impl Default for CreatePicProcessJobRequest {
    fn default() -> Self {
        Self {
            tag: "PicProcess".into(),
            input: PicProcessJobInput::default(),
            operation: PicProcessJobOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// 任务输入
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct PicProcessJobInput {
    /// 对象键
    #[builder(into)]
    #[serde(rename = "Object")]
    pub object: String,
}

/// 任务操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct PicProcessJobOperation {
    /// 模板 ID（优先于 PicProcess）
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

    /// 处理参数
    #[serde(
        rename = "PicProcess",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub pic_process: Option<PicProcessParams>,

    /// 输出
    #[serde(rename = "Output", default, skip_serializing_if = "Option::is_none")]
    pub output: Option<CiMediaOutput>,

    /// 处理结果（仅响应；不参与序列化）
    #[serde(rename = "PicProcessResult", default, skip_serializing)]
    pub pic_process_result: Option<ImageProcessResult>,

    /// 透传数据
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    pub user_data: Option<String>,

    /// 优先级
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    pub job_level: Option<String>,
}

/// 提交图片处理任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreatePicProcessJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<PicProcessJobDetail>,
}

/// 查询任务响应（类型化 `Operation`）
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribePicProcessJobResult {
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<PicProcessJobDetail>,
    /// 不存在的任务 ID
    #[serde(rename = "NonExistJobIds", default)]
    pub non_exist_job_ids: Option<String>,
}

/// 图片处理任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct PicProcessJobDetail {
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
    /// 输入
    #[serde(rename = "Input", default)]
    pub input: Option<PicProcessJobDetailInput>,
    /// 操作
    #[serde(rename = "Operation", default)]
    pub operation: Option<PicProcessJobOperation>,
}

/// 任务详情输入
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct PicProcessJobDetailInput {
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 桶 ID
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 对象键
    #[serde(rename = "Object", default)]
    pub object: Option<String>,
}

/// 图片处理任务回调
///
/// 官方文档：
/// - COS：<https://cloud.tencent.com/document/product/436/119456>
/// - CI：<https://cloud.tencent.com/document/product/460/84950>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "Response")]
pub struct PicProcessJobCallback {
    /// 固定 `TaskFinish`
    #[serde(rename = "EventName", default)]
    pub event_name: Option<String>,
    /// 任务详情
    #[serde(rename = "JobsDetail", default)]
    pub jobs_detail: Vec<PicProcessJobDetail>,
}

/// 查询图片处理队列选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribePicProcessQueuesOptions {
    /// 队列 ID，逗号分隔
    #[builder(into)]
    #[cos(query = "queueIds")]
    pub queue_ids: Option<String>,

    /// `Active` / `Paused`
    #[builder(into)]
    #[cos(query = "state")]
    pub state: Option<String>,

    /// 页码
    #[builder(into)]
    #[cos(query = "pageNumber")]
    pub page_number: Option<String>,

    /// 每页数量
    #[builder(into)]
    #[cos(query = "pageSize")]
    pub page_size: Option<String>,
}

/// 图片处理队列
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct PicProcessQueue {
    /// 队列 ID
    #[serde(rename = "QueueId", default)]
    pub queue_id: Option<String>,
    /// 名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 状态
    #[serde(rename = "State", default)]
    pub state: Option<String>,
    /// 回调配置
    #[serde(rename = "NotifyConfig", default)]
    pub notify_config: Option<NotifyConfig>,
    /// 最大长度
    #[serde(rename = "MaxSize", default)]
    pub max_size: Option<i32>,
    /// 最大并发
    #[serde(rename = "MaxConcurrent", default)]
    pub max_concurrent: Option<i32>,
    /// 类别
    #[serde(rename = "Category", default)]
    pub category: Option<String>,
    /// 更新时间
    #[serde(rename = "UpdateTime", default)]
    pub update_time: Option<String>,
    /// 创建时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 所属桶
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
}

/// 查询队列响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribePicProcessQueuesResult {
    /// RequestId
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 总数
    #[serde(rename = "TotalCount", default)]
    pub total_count: Option<i32>,
    /// 页码
    #[serde(rename = "PageNumber", default)]
    pub page_number: Option<i32>,
    /// 每页数量
    #[serde(rename = "PageSize", default)]
    pub page_size: Option<i32>,
    /// 队列列表
    #[serde(rename = "QueueList", default)]
    pub queue_list: Vec<PicProcessQueue>,
    /// 不存在的队列 ID
    #[serde(rename = "NonExistPIDs", default)]
    pub non_exist_pids: Vec<String>,
}

/// 更新队列请求
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct UpdatePicProcessQueueRequest {
    /// 队列名称
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,

    /// `Active` / `Paused`
    #[builder(into)]
    #[serde(rename = "State")]
    pub state: String,

    /// 回调配置
    #[serde(rename = "NotifyConfig")]
    pub notify_config: NotifyConfig,
}

/// 更新队列响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct UpdatePicProcessQueueResult {
    /// RequestId
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 队列
    #[serde(rename = "Queue", default)]
    pub queue: Option<PicProcessQueue>,
}
