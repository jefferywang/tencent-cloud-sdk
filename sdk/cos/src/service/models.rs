use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::CosOptions;

/// Get Service 请求选项
///
/// 所有字段均为查询参数，`None` 字段不会出现在请求中
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ServiceGetOptions {
    /// 按标签键过滤
    #[cos(query = "tagkey")]
    #[builder(into)]
    pub tag_key: Option<String>,

    /// 按标签值过滤
    #[cos(query = "tagvalue")]
    #[builder(into)]
    pub tag_value: Option<String>,

    /// 单次返回最大 Bucket 数量
    #[cos(query = "max-keys")]
    #[builder(into)]
    pub max_keys: Option<u32>,

    /// 分页标记
    #[cos(query = "marker")]
    #[builder(into)]
    pub marker: Option<String>,

    /// 按区域过滤
    #[cos(query = "region")]
    #[builder(into)]
    pub region: Option<String>,

    /// 按创建时间过滤
    #[cos(query = "create-time")]
    #[builder(into)]
    pub create_time: Option<String>,

    /// 范围
    #[cos(query = "range")]
    #[builder(into)]
    pub range: Option<String>,
}

/// Get Service 返回结果
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename = "ListAllMyBucketsResult")]
pub struct ServiceGetResult {
    /// 所有者信息
    #[serde(rename = "Owner", default)]
    pub owner: Owner,
    /// 存储桶列表
    #[serde(rename = "Buckets", default)]
    pub buckets: BucketList,
    /// 分页标记
    #[serde(rename = "Marker", default)]
    pub marker: String,
    /// 下一页标记
    #[serde(rename = "NextMarker", default)]
    pub next_marker: String,
    /// 是否被截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,
}

/// 资源所有者
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Owner {
    /// UIN
    #[serde(rename = "uin", default, skip_serializing_if = "Option::is_none")]
    pub uin: Option<String>,

    /// 所有者 ID
    #[serde(rename = "ID", default)]
    pub id: String,

    /// 显示名称
    #[serde(rename = "DisplayName", default)]
    pub display_name: String,
}

/// 存储桶列表包装
#[derive(Debug, Clone, Default, Deserialize)]
pub struct BucketList {
    /// 存储桶列表
    #[serde(rename = "Bucket", default)]
    pub bucket: Vec<BucketInfo>,
}

/// 存储桶信息
#[derive(Debug, Clone, Default, Deserialize)]
pub struct BucketInfo {
    /// 存储桶名称
    #[serde(rename = "Name", default)]
    pub name: String,
    /// 所属地域
    #[serde(rename = "Location", default)]
    pub location: String,
    /// 创建日期
    #[serde(rename = "CreationDate", default)]
    pub creation_date: String,
    /// 存储桶类型
    #[serde(rename = "BucketType", default)]
    pub bucket_type: String,
    /// 存储桶 Type 字段
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub type_field: Option<String>,
}
