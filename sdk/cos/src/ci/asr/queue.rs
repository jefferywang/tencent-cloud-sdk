//! 智能语音队列
//!
//! 官方文档：
//! - 查询：
//!   - COS：<https://cloud.tencent.com/document/product/436/120972>
//!   - CI：<https://cloud.tencent.com/document/product/460/46234>
//! - 更新：
//!   - COS：<https://cloud.tencent.com/document/product/436/120973>
//!   - CI：<https://cloud.tencent.com/document/product/460/46235>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use super::super::shared::NotifyConfig;
use crate::FromHttpResponse;

/// 查询智能语音队列选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeAsrQueuesOptions {
    /// 队列 ID 列表，逗号分隔
    #[builder(into)]
    #[cos(query = "queueIds")]
    pub queue_ids: Option<String>,
    /// `Active` / `Paused`
    #[builder(into)]
    #[cos(query = "state")]
    pub state: Option<String>,
    /// 页码
    #[cos(query = "pageNumber")]
    pub page_number: Option<i32>,
    /// 页大小
    #[cos(query = "pageSize")]
    pub page_size: Option<i32>,
}

/// 智能语音队列信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AsrQueue {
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
    /// 队列最大长度
    #[serde(rename = "MaxSize", default)]
    pub max_size: Option<i32>,
    /// 最大并发数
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
    /// 所属存储桶
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
}

/// 查询智能语音队列响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeAsrQueuesResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 总数
    #[serde(rename = "TotalCount", default)]
    pub total_count: Option<i32>,
    /// 页码
    #[serde(rename = "PageNumber", default)]
    pub page_number: Option<i32>,
    /// 页大小
    #[serde(rename = "PageSize", default)]
    pub page_size: Option<i32>,
    /// 队列列表
    #[serde(rename = "QueueList", default)]
    pub queue_list: Vec<AsrQueue>,
    /// 不存在的队列 ID
    #[serde(rename = "NonExistPIDs", default)]
    pub non_exist_pids: Vec<String>,
}

/// 更新智能语音队列请求
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct UpdateAsrQueueRequest {
    /// 名称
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

/// 更新智能语音队列响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct UpdateAsrQueueResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 队列信息
    #[serde(rename = "Queue", default)]
    pub queue: Option<AsrQueue>,
}
