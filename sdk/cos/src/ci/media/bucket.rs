//! 媒体处理服务开通 / 查询 / 关闭 & HLS 播放密钥
//!
//! 官方文档：
//! - 开通：COS <https://cloud.tencent.com/document/product/436/115297> · CI <https://cloud.tencent.com/document/product/460/72823>
//! - 查询：COS <https://cloud.tencent.com/document/product/436/115298> · CI <https://cloud.tencent.com/document/product/460/38914>
//! - 关闭：COS <https://cloud.tencent.com/document/product/436/115299> · CI <https://cloud.tencent.com/document/product/460/79399>
//! - 更新密钥：COS <https://cloud.tencent.com/document/product/436/115308> · CI <https://cloud.tencent.com/document/product/460/104328>
//! - 查询密钥：COS <https://cloud.tencent.com/document/product/436/115309> · CI <https://cloud.tencent.com/document/product/460/104329>

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// MediaBucket 信息
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaBucketInfo {
    #[serde(rename = "BucketId", default)]
    /// 所属存储桶
    pub bucket_id: Option<String>,
    #[serde(rename = "Name", default)]
    /// 名称
    pub name: Option<String>,
    #[serde(rename = "Region", default)]
    /// 地域
    pub region: Option<String>,
    #[serde(rename = "CreateTime", default)]
    /// 创建时间
    pub create_time: Option<String>,
    #[serde(rename = "PlayKeyList", default)]
    /// 播放密钥列表
    pub play_key_list: Option<MediaPlayKeyList>,
}

/// HLS 播放密钥
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct MediaPlayKeyList {
    #[serde(rename = "MasterPlayKey", default)]
    /// 主播放密钥
    pub master_play_key: Option<String>,
    #[serde(rename = "BackupPlayKey", default)]
    /// 备播放密钥
    pub backup_play_key: Option<String>,
}

/// 开通媒体处理响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct CreateMediaBucketResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "MediaBucket", default)]
    /// MediaBucket
    pub media_bucket: Option<MediaBucketInfo>,
}

/// 查询 MediaBucket 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct DescribeMediaBucketsOptions {
    #[builder(into)]
    #[cos(query = "regions")]
    /// regions
    pub regions: Option<String>,
    #[builder(into)]
    #[cos(query = "bucketNames")]
    /// bucket names
    pub bucket_names: Option<String>,
    #[builder(into)]
    #[cos(query = "bucketName")]
    /// bucket name
    pub bucket_name: Option<String>,
    #[cos(query = "pageNumber")]
    /// 页码
    pub page_number: Option<i32>,
    #[cos(query = "pageSize")]
    /// 页大小
    pub page_size: Option<i32>,
}

/// 查询 MediaBucket 响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DescribeMediaBucketsResult {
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
    #[serde(rename = "MediaBucketList", default)]
    /// 媒体处理桶列表
    pub media_bucket_list: Vec<MediaBucketInfo>,
}

/// 关闭媒体处理响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct DeleteMediaBucketResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "BucketName", default)]
    /// BucketName
    pub bucket_name: Option<String>,
}

/// 更新 / 查询播放密钥响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct MediaPlayKeyResult {
    #[serde(rename = "RequestId", default)]
    /// 请求 ID
    pub request_id: Option<String>,
    #[serde(rename = "PlayKeyList", default)]
    /// 播放密钥列表
    pub play_key_list: Option<MediaPlayKeyList>,
}

/// 更新播放密钥选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct UpdateMediaPlayKeyOptions {
    #[builder(into)]
    #[cos(query = "masterPlayKey")]
    /// 主播放密钥
    pub master_play_key: Option<String>,
    #[builder(into)]
    #[cos(query = "backupPlayKey")]
    /// 备播放密钥
    pub backup_play_key: Option<String>,
}
