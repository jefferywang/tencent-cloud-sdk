//! 媒体处理队列
//!
//! 官方文档：
//! - 查询：COS <https://cloud.tencent.com/document/product/436/115300> · CI <https://cloud.tencent.com/document/product/460/38913>
//! - 更新：COS <https://cloud.tencent.com/document/product/436/115301> · CI <https://cloud.tencent.com/document/product/460/42324>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::super::shared::NotifyConfig;
use crate::FromHttpResponse;

/// 查询媒体队列选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeMediaQueuesOptions {
    #[builder(into)]
    #[cos(query = "queueIds")]
    /// queue ids
    pub queue_ids: Option<String>,
    #[builder(into)]
    #[cos(query = "state")]
    /// 状态
    pub state: Option<String>,
    /// `CateAll` / `Transcoding` / `SpeedTranscoding`
    #[builder(into)]
    #[cos(query = "category")]
    pub category: Option<String>,
    #[builder(into)]
    #[cos(query = "pageNumber")]
    /// 页码
    pub page_number: Option<String>,
    #[builder(into)]
    #[cos(query = "pageSize")]
    /// 页大小
    pub page_size: Option<String>,
}

/// 媒体队列
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaQueue {
    #[serde(rename = "QueueId", default)]
    /// 队列 ID
    pub queue_id: Option<String>,
    #[serde(rename = "Name", default)]
    /// 名称
    pub name: Option<String>,
    #[serde(rename = "State", default)]
    /// 状态
    pub state: Option<String>,
    #[serde(rename = "NotifyConfig", default)]
    /// 回调配置
    pub notify_config: Option<NotifyConfig>,
    #[serde(rename = "MaxSize", default)]
    /// MaxSize
    pub max_size: Option<i32>,
    #[serde(rename = "MaxConcurrent", default)]
    /// MaxConcurrent
    pub max_concurrent: Option<i32>,
    #[serde(rename = "Category", default)]
    /// 模板属性（Custom / Official）
    pub category: Option<String>,
    #[serde(rename = "UpdateTime", default)]
    /// 更新时间
    pub update_time: Option<String>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
    #[serde(rename = "BucketId", default)]
    /// 所属存储桶
    pub bucket_id: Option<String>,
}

/// 查询队列响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaQueuesResult {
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
    #[serde(rename = "QueueList", default)]
    /// 队列列表
    pub queue_list: Vec<MediaQueue>,
    #[serde(rename = "NonExistPIDs", default)]
    /// NonExistPIDs
    pub non_exist_pids: Vec<String>,
}

/// 更新队列请求
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct UpdateMediaQueueRequest {
    #[builder(into)]
    #[serde(rename = "Name")]
    /// 名称
    pub name: String,
    #[builder(into)]
    #[serde(rename = "State")]
    /// 状态
    pub state: String,
    #[serde(rename = "NotifyConfig")]
    /// 回调配置
    pub notify_config: NotifyConfig,
}

/// 更新队列响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct UpdateMediaQueueResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "Queue", default)]
    /// 队列信息
    pub queue: Option<MediaQueue>,
}
