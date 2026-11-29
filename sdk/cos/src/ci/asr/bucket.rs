//! 智能语音服务开通 / 查询 / 关闭
//!
//! 官方文档：
//! - 开通：
//!   - COS：<https://cloud.tencent.com/document/product/436/120969>
//!   - CI：<https://cloud.tencent.com/document/product/460/95754>
//! - 查询：
//!   - COS：<https://cloud.tencent.com/document/product/436/120970>
//!   - CI：<https://cloud.tencent.com/document/product/460/46232>
//! - 关闭：
//!   - COS：<https://cloud.tencent.com/document/product/436/120971>
//!   - CI：<https://cloud.tencent.com/document/product/460/95755>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// 智能语音桶信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AsrBucketInfo {
    /// 存储桶 ID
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

/// 开通智能语音服务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateAsrBucketResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 智能语音桶信息
    #[serde(rename = "AsrBucket", default)]
    pub asr_bucket: Option<AsrBucketInfo>,
}

/// 查询智能语音服务选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeAsrBucketsOptions {
    /// 地域列表，逗号分隔
    #[builder(into)]
    #[cos(query = "regions")]
    pub regions: Option<String>,
    /// 存储桶名称列表
    #[builder(into)]
    #[cos(query = "bucketNames")]
    pub bucket_names: Option<String>,
    /// 存储桶名称前缀
    #[builder(into)]
    #[cos(query = "bucketName")]
    pub bucket_name: Option<String>,
    /// 页码
    #[cos(query = "pageNumber")]
    pub page_number: Option<i32>,
    /// 页大小
    #[cos(query = "pageSize")]
    pub page_size: Option<i32>,
}

/// 查询智能语音服务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeAsrBucketsResult {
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
    /// 智能语音桶列表
    #[serde(rename = "AsrBucketList", default)]
    pub asr_bucket_list: Vec<AsrBucketInfo>,
}

/// 关闭智能语音服务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DeleteAsrBucketResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 存储桶名称
    #[serde(rename = "BucketName", default)]
    pub bucket_name: Option<String>,
}
