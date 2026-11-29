//! 文档处理服务开通 / 查询 / 关闭
//!
//! 官方文档：
//! - 开通：
//!   - COS：<https://cloud.tencent.com/document/product/436/121084>
//!   - CI：<https://cloud.tencent.com/document/product/460/103608>
//! - 查询：
//!   - COS：<https://cloud.tencent.com/document/product/436/121085>
//!   - CI：<https://cloud.tencent.com/document/product/460/46945>
//! - 关闭：
//!   - COS：<https://cloud.tencent.com/document/product/436/121086>
//!   - CI：<https://cloud.tencent.com/document/product/460/102928>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// 文档处理桶信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct DocBucketInfo {
    /// 存储桶 ID
    #[serde(rename = "BucketId", default)]
    pub bucket_id: Option<String>,
    /// 名称
    #[serde(rename = "Name", default)]
    pub name: Option<String>,
    /// 地域
    #[serde(rename = "Region", default)]
    pub region: Option<String>,
    /// 创建 / 开通时间
    #[serde(rename = "CreateTime", default)]
    pub create_time: Option<String>,
    /// 存储桶别名
    #[serde(rename = "AliasBucketId", default)]
    pub alias_bucket_id: Option<String>,
}

/// 开通文档处理服务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateDocBucketResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 文档处理桶信息
    #[serde(rename = "DocBucket", default)]
    pub doc_bucket: Option<DocBucketInfo>,
}

/// 查询文档处理开通状态选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeDocBucketsOptions {
    /// 地域列表，逗号分隔
    #[builder(into)]
    #[cos(query = "regions")]
    pub regions: Option<String>,
    /// 存储桶名称列表，逗号分隔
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

/// 查询文档处理开通状态响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeDocBucketsResult {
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
    /// 文档处理桶列表
    #[serde(rename = "DocBucketList", default)]
    pub doc_bucket_list: Vec<DocBucketInfo>,
}

/// 关闭文档处理服务响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DeleteDocBucketResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 存储桶名称
    #[serde(rename = "BucketName", default)]
    pub bucket_name: Option<String>,
}
