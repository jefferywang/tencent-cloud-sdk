//! AI 内容识别服务开通 / 查询 / 关闭
//!
//! 官方文档：
//! - 开通：
//!   - COS：<https://cloud.tencent.com/document/product/436/116674>
//!   - CI：<https://cloud.tencent.com/document/product/460/79593>
//! - 查询：
//!   - COS：<https://cloud.tencent.com/document/product/436/116675>
//!   - CI：<https://cloud.tencent.com/document/product/460/79594>
//! - 关闭：
//!   - COS：<https://cloud.tencent.com/document/product/436/121105>
//!   - CI：<https://cloud.tencent.com/document/product/460/95752>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// AI 内容识别桶信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct AiBucketInfo {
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

/// 开通 AI 内容识别响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateAiBucketResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// AI 桶信息
    #[serde(rename = "AiBucket", default)]
    pub ai_bucket: Option<AiBucketInfo>,
}

/// 查询 AI 内容识别桶选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeAiBucketsOptions {
    /// 地域列表，逗号分隔
    #[builder(into)]
    #[cos(query = "regions")]
    pub regions: Option<String>,
    /// 存储桶名称列表
    #[builder(into)]
    #[cos(query = "bucketNames")]
    pub bucket_names: Option<String>,
    /// 存储桶名称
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

/// 查询 AI 内容识别桶响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeAiBucketsResult {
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
    /// AI 桶列表
    #[serde(rename = "AiBucketList", default)]
    pub ai_bucket_list: Vec<AiBucketInfo>,
}

/// 关闭 AI 内容识别响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DeleteAiBucketResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 存储桶名称
    #[serde(rename = "BucketName", default)]
    pub bucket_name: Option<String>,
}
