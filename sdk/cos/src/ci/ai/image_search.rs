//! 以图搜图（旧版图库）
//!
//! 官方文档：
//! - 开通：<https://cloud.tencent.com/document/product/460/63899>
//! - 添加图库图片：<https://cloud.tencent.com/document/product/460/63900>
//! - 图片搜索：<https://cloud.tencent.com/document/product/460/63901>
//! - 删除图库图片：<https://cloud.tencent.com/document/product/460/63902>
//!
//! 以图搜图自 2024-06-01 起不再更新，新能力见 MetaInsight。

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::FromHttpResponse;

/// 开通以图搜图请求体（`POST /ImageSearchBucket`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct CreateImageSearchBucketRequest {
    /// 图库容量限制（开通后不可改）
    #[serde(rename = "MaxCapacity")]
    pub max_capacity: i32,

    /// 图库访问 QPS 限制，默认 10
    #[serde(rename = "MaxQps", skip_serializing_if = "Option::is_none")]
    pub max_qps: Option<i32>,
}

/// 添加图库图片请求体（`POST /{key}?ci-process=ImageSearch&action=AddImage`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct AddSearchImageRequest {
    /// 物品 ID，最多 64 个字符；已存在则追加图片
    #[builder(into)]
    #[serde(rename = "EntityId")]
    pub entity_id: String,

    /// 用户自定义内容，查询时原样带回，最多 4096 个字符
    #[builder(into)]
    #[serde(rename = "CustomContent", skip_serializing_if = "Option::is_none")]
    pub custom_content: Option<String>,

    /// 自定义标签 JSON 字符串，最多 10 个
    #[builder(into)]
    #[serde(rename = "Tags", skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
}

/// 图片搜索查询参数（`GET /{key}?ci-process=ImageSearch&action=SearchImage`）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct SearchImageOptions {
    /// 仅返回 Score 超过该阈值的结果，默认 0
    #[cos(query = "MatchThreshold")]
    pub match_threshold: Option<i32>,
    /// 起始序号，默认 0
    #[cos(query = "Offset")]
    pub offset: Option<i32>,
    /// 返回数量，默认 10，最大 100
    #[cos(query = "Limit")]
    pub limit: Option<i32>,
    /// 针对入库 Tags 的过滤表达式
    #[builder(into)]
    #[cos(query = "Filter")]
    pub filter: Option<String>,
}

/// 图片搜索命中项
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct SearchImageInfo {
    /// 物品 ID
    #[serde(rename = "EntityId", default)]
    pub entity_id: Option<String>,
    /// 自定义内容
    #[serde(rename = "CustomContent", default)]
    pub custom_content: Option<String>,
    /// 自定义标签
    #[serde(rename = "Tags", default)]
    pub tags: Option<String>,
    /// 图片名称
    #[serde(rename = "PicName", default)]
    pub pic_name: Option<String>,
    /// 相似度
    #[serde(rename = "Score", default)]
    pub score: Option<i32>,
}

/// 图片搜索响应
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Response")]
pub struct SearchImageResult {
    /// 请求 ID
    #[serde(rename = "RequestId", default)]
    pub request_id: Option<String>,
    /// 命中数量
    #[serde(rename = "Count", default)]
    pub count: Option<i32>,
    /// 命中图片列表
    #[serde(rename = "ImageInfos", default)]
    pub image_infos: Vec<SearchImageInfo>,
}

/// 删除图库图片请求体（`POST /?ci-process=ImageSearch&action=DeleteImage`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "Request")]
pub struct DeleteSearchImageRequest {
    /// 物品 ID
    #[builder(into)]
    #[serde(rename = "EntityId")]
    pub entity_id: String,
}
