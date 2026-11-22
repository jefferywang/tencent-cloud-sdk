use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::{CosOptions, FromHttpResponse, Region};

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
#[derive(Debug, Clone, Default, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListAllMyBucketsResult")]
pub struct ServiceGetResult {
    /// 存储桶持有者信息
    #[serde(rename = "Owner", default)]
    pub owner: Owner,

    /// 存储桶列表
    #[serde(rename = "Buckets", default)]
    pub buckets: BucketList,

    /// 分页标记，表示本次 GetService（ListBuckets）的起点
    #[serde(rename = "Marker", default)]
    pub marker: String,

    /// 下一页标记，未返回所有结果时，作为下次 GetService 请求的 marker 参数
    #[serde(rename = "NextMarker", default)]
    pub next_marker: String,

    /// 是否被截断。是否所有的结果都已经返回，
    /// `true`：表示本次没有返回全部结果。
    /// `false`：表示本次已经返回了全部结果。
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,
}

/// 资源所有者
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Owner {
    /// 所有者 ID，存储桶持有者的完整 ID，格式为 `qcs::cam::uin/[OwnerUin]:uin/[OwnerUin]`，
    /// 例如：`qcs::cam::uin/100000000001:uin/100000000001`
    #[serde(rename = "ID", default)]
    pub id: String,

    /// 存储桶持有者的名字
    #[serde(rename = "DisplayName", default)]
    pub display_name: String,
}

/// 存储桶列表包装
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BucketList {
    /// 存储桶列表
    #[serde(rename = "Bucket", default)]
    pub bucket: Vec<BucketInfo>,
}

/// 存储桶信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BucketInfo {
    /// 存储桶名称，格式为 `<BucketName-APPID>`，例如 `examplebucket-1250000000`
    #[serde(rename = "Name", default)]
    pub name: String,

    /// 存储桶所在地域
    #[serde(rename = "Location", default)]
    pub location: Region,

    /// 创建日期
    #[serde(rename = "CreationDate", default)]
    pub creation_date: String,

    /// 存储桶类型
    #[serde(rename = "BucketType", default)]
    pub bucket_type: String,

    /// 存储桶 Type 字段
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub type_field: Option<String>,

    /// OFS 类型标记
    #[serde(rename = "OFSType", default, skip_serializing_if = "Option::is_none")]
    pub ofs_type: Option<bool>,

    /// 可用区类型
    #[serde(rename = "AZType", default, skip_serializing_if = "Option::is_none")]
    pub az_type: Option<String>,

    /// Rapid：绑定的 VPC ID
    #[serde(rename = "VpcId", default, skip_serializing_if = "Option::is_none")]
    pub vpc_id: Option<String>,

    /// Rapid：绑定的子网 ID
    #[serde(rename = "SubnetId", default, skip_serializing_if = "Option::is_none")]
    pub subnet_id: Option<String>,

    /// Rapid：可用区，如 `ap-guangzhou-3`
    #[serde(rename = "Zone", default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,

    /// Rapid：桶状态（`Creating` / `Available` / `Deleting`）
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}
