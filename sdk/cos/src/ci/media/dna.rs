//! 视频 DNA 库查询
//!
//! 官方文档：
//! - 提交任务：COS <https://cloud.tencent.com/document/product/436/115311> · CI <https://cloud.tencent.com/document/product/460/96115>
//! - 查询 DNA 库：COS <https://cloud.tencent.com/document/product/436/115313> · CI <https://cloud.tencent.com/document/product/460/96117>
//! - 查询 DNA 库文件：COS <https://cloud.tencent.com/document/product/436/115312> · CI <https://cloud.tencent.com/document/product/460/96116>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::super::shared::CallBackMqConfig;
use super::jobs::{MediaJobDetailInput, MediaProcessJobInput};
use crate::FromHttpResponse;

/// 查询 DNA 库选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDnaDbsOptions {
    #[builder(into)]
    #[cos(query = "ids")]
    /// ids
    pub ids: Option<String>,
    #[cos(query = "pageNumber")]
    /// 页码
    pub page_number: Option<i32>,
    #[cos(query = "pageSize")]
    /// 页大小
    pub page_size: Option<i32>,
}

/// DNA 库配置
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DnaDbConfig {
    #[serde(rename = "DnaDbId", default)]
    /// DNA 库 ID
    pub dna_db_id: Option<String>,
    #[serde(rename = "DnaDbName", default)]
    /// DnaDbName
    pub dna_db_name: Option<String>,
    #[serde(rename = "Capacity", default)]
    /// Capacity
    pub capacity: Option<i64>,
    #[serde(rename = "UsedCapacity", default)]
    /// UsedCapacity
    pub used_capacity: Option<i64>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
    #[serde(rename = "UpdateTime", default)]
    /// 更新时间
    pub update_time: Option<String>,
}

/// 查询 DNA 库响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDnaDbsResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "TotalCount", default)]
    /// 总数
    pub total_count: Option<i32>,
    #[serde(rename = "PageNumber", default)]
    /// 页码
    pub page_number: Option<i32>,
    #[serde(rename = "PageSize", default)]
    /// 页大小
    pub page_size: Option<i32>,
    #[serde(rename = "DNADbConfig", default)]
    /// DNADbConfig
    pub dna_db_config: Vec<DnaDbConfig>,
    #[serde(rename = "NonExistIDs", default)]
    /// 不存在的 ID
    pub non_exist_ids: Option<String>,
}

/// 查询 DNA 库文件选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDnaDbFilesOptions {
    #[builder(into)]
    #[cos(query = "dnaDbId")]
    /// DNA 库 ID
    pub dna_db_id: String,
    #[builder(into)]
    #[cos(query = "object")]
    /// 对象键
    pub object: Option<String>,
    #[cos(query = "pageNumber")]
    /// 页码
    pub page_number: Option<i32>,
    #[cos(query = "pageSize")]
    /// 页大小
    pub page_size: Option<i32>,
}

/// DNA 库文件
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DnaDbFile {
    #[serde(rename = "Object", default)]
    /// 对象键
    pub object: Option<String>,
    #[serde(rename = "VideoId", default)]
    /// VideoId
    pub video_id: Option<String>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<i32>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
}

/// 查询 DNA 库文件响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDnaDbFilesResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "TotalCount", default)]
    /// 总数
    pub total_count: Option<i32>,
    #[serde(rename = "PageNumber", default)]
    /// 页码
    pub page_number: Option<i32>,
    #[serde(rename = "PageSize", default)]
    /// 页大小
    pub page_size: Option<i32>,
    #[serde(rename = "DNADbFiles", default)]
    /// DNADbFiles
    pub dna_db_files: Vec<DnaDbFile>,
}

// ---------------------------------------------------------------------------
// DNA 异步任务
// ---------------------------------------------------------------------------

/// DNA 配置
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaDnaConfig {
    /// `GetFingerPrint` / `FindSimilarVideo` / `DeleteFingerPrint`
    #[builder(into)]
    #[serde(rename = "RuleType")]
    pub rule_type: String,
    #[builder(into)]
    #[serde(rename = "DnaDbId")]
    /// DNA 库 ID
    pub dna_db_id: String,
    #[builder(into)]
    #[serde(rename = "VideoId", default, skip_serializing_if = "Option::is_none")]
    /// VideoId
    pub video_id: Option<String>,
}

/// DNA 操作
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MediaDnaOperation {
    #[serde(rename = "DnaConfig")]
    /// DNA 配置
    pub dna_config: MediaDnaConfig,
    #[builder(into)]
    #[serde(rename = "UserData", default, skip_serializing_if = "Option::is_none")]
    /// 透传用户信息
    pub user_data: Option<String>,
    #[builder(into)]
    #[serde(rename = "JobLevel", default, skip_serializing_if = "Option::is_none")]
    /// 任务优先级
    pub job_level: Option<String>,
    #[serde(rename = "DnaResult", default, skip_serializing)]
    /// DNA 结果
    pub dna_result: Option<MediaDnaResult>,
}

/// DNA 结果
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaDnaResult {
    #[serde(rename = "VideoId", default)]
    /// VideoId
    pub video_id: Option<String>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<i32>,
    #[serde(rename = "Detection", default)]
    /// Detection
    pub detection: Vec<MediaDnaDetection>,
}

/// DNA 相似检测项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaDnaDetection {
    #[serde(rename = "VideoId", default)]
    /// VideoId
    pub video_id: Option<String>,
    #[serde(rename = "Similar", default)]
    /// Similar
    pub similar: Option<i32>,
    #[serde(rename = "SimilarDuration", default)]
    /// SimilarDuration
    pub similar_duration: Option<i32>,
    #[serde(rename = "Duration", default)]
    /// 时长
    pub duration: Option<i32>,
}

/// 提交 DNA 任务
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateMediaDnaJobRequest {
    #[builder(into)]
    #[serde(rename = "Tag")]
    /// Tag
    pub tag: String,
    #[serde(rename = "Input")]
    /// 输入
    pub input: MediaProcessJobInput,
    #[serde(rename = "Operation")]
    /// 操作规则
    pub operation: MediaDnaOperation,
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

impl Default for CreateMediaDnaJobRequest {
    fn default() -> Self {
        Self {
            tag: "DNA".into(),
            input: MediaProcessJobInput::default(),
            operation: MediaDnaOperation::default(),
            call_back_format: None,
            call_back_type: None,
            call_back: None,
            call_back_mq_config: None,
        }
    }
}

/// DNA 任务详情
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MediaDnaJobDetail {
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
    pub operation: Option<MediaDnaOperation>,
}

/// DNA 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaDnaJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaDnaJobDetail>,
}

/// 查询 DNA 任务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaDnaJobResult {
    #[serde(rename = "JobsDetail", default)]
    /// 任务详情
    pub jobs_detail: Vec<MediaDnaJobDetail>,
    #[serde(rename = "NonExistJobIds", default)]
    /// 不存在的任务 ID
    pub non_exist_job_ids: Option<String>,
}
