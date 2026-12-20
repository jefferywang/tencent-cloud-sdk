//! KV 存储相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 组件被引用的实例信息，用于展示该组件与边缘函数等资源的绑定关系。当边缘函数需要访问组件（如 KV 命名空间）时，会建立引用关系，通过此结构体可查看引用的具体实例详情及所属站点信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ComponentReference {
    /// 引用的实例类型。取值有： edge-function：边缘函数。
    pub reference_type: Option<String>,
    /// 引用的实例 ID。根据 ReferenceType 的取值不同，返回对应的实例 ID： 当 ReferenceType 为 edge-function 时：返回边缘函数
    /// ID，格式形如：ef-2vc5oe9mzqhm。
    pub reference_id: Option<String>,
    /// 引用的实例名称。根据 ReferenceType 的取值不同，返回对应的实例名称： 当 ReferenceType 为 edge-function 时：返回边缘函数名称。
    pub reference_name: Option<String>,
    /// 站点 ID。引用该命名空间的实例所属的站点标识。
    pub zone_id: Option<String>,
    /// 站点名称。引用该命名空间的实例所属的站点名称。
    pub zone_name: Option<String>,
    /// 引用该命名空间的实例所属站点的别名。若未设置站点别名，则返回空字符串。
    pub alias_zone_name: Option<String>,
}

/// `CreateEdgeKVNamespaceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130189>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateEdgeKVNamespaceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 命名空间名称。输入内容有以下限制：支持输入 1-50 个字符，允许的字符为 a-z、A-Z、0-9、-，且 – 不能单独注册或连续使用，不能放在开头或结尾。在同站点下，名称需保证唯一。
    #[builder(into)]
    pub namespace: String,
    /// 命名空间描述。用于说明命名空间的用途或业务含义。最大支持 256 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}

/// `DeleteEdgeKVNamespaceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130188>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteEdgeKVNamespaceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 要删除的命名空间名称。
    #[builder(into)]
    pub namespace: String,
}

/// `DescribeEdgeKVNamespacesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130187>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeEdgeKVNamespacesRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 分页查询偏移量。默认值：0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询限制数目。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 排序依据，取值有： created-on：创建时间； updated-on：更新时间。 默认值为 created-on。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_by: Option<String>,
    /// 列表排序方式，取值有： asc：升序排列； desc：降序排列。 默认值为 desc。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sort_order: Option<String>,
    /// 过滤条件，Filters.Values 的上限为 20。该参数不填写时，返回站点 ID 下全部 KV 命名空间。详细的过滤条件如下： namespace：按照 KV
    /// 命名空间名称进行过滤，支持模糊查询； remark：按照命名空间描述进行过滤，支持模糊查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribeEdgeKVNamespacesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130187>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeEdgeKVNamespacesResponse {
    /// 符合条件的命名空间总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// KV 命名空间信息列表。若无符合条件的命名空间，则返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub kv_namespaces: Vec<KVNamespace>,
}

/// `EdgeKVDeleteRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130186>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EdgeKVDeleteRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 命名空间名称。
    #[builder(into)]
    pub namespace: String,
    /// 键名列表。数组长度上限为 20。每个键名不能为空，长度为 1-512 个字符，支持合法 UTF-8 字符。删除单个键时传入包含一个元素的数组。
    #[builder(into)]
    pub keys: Vec<String>,
}

/// `EdgeKVGetRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130185>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EdgeKVGetRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 命名空间名称。可通过 DescribeEdgeKVNamespaces 接口获取站点下的命名空间列表。
    #[builder(into)]
    pub namespace: String,
    /// 键名列表。数组长度上限为 20。每个键名不能为空，长度为 1-512 个字符，支持合法 UTF-8 字符。查询单个键时传入包含一个元素的数组。
    #[builder(into)]
    pub keys: Vec<String>,
}

/// `EdgeKVGetResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130185>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeKVGetResponse {
    /// 键值对数据列表。按入参 Keys 的顺序依次返回结果，若某键不存在，则对应项的 Value 字段返回空字符串。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<KeyValuePair>,
}

/// `EdgeKVListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130184>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EdgeKVListRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 命名空间名称。
    #[builder(into)]
    pub namespace: String,
    /// 键名前缀过滤。只返回以指定前缀开头的键名，长度为 1-512 个字符。不填写表示返回所有键名；不允许传入空字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub prefix: Option<String>,
    /// 游标位置。标识当前查询的起始位置，用于遍历大量数据。首次查询时不填写，从头开始遍历；后续查询时填写上一次返回的 Cursor 值，从该位置继续向后遍历。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cursor: Option<String>,
    /// 返回的键名数量。默认值：20，最大值：1000。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `EdgeKVListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130184>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EdgeKVListResponse {
    /// 键名列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub keys: Vec<String>,
    /// 游标位置。标识当前遍历的位置，用于获取下一批数据。将此值填入下次请求的 Cursor 参数中，可继续向后遍历。若为空字符串，表示已遍历完所有数据。
    pub cursor: Option<String>,
}

/// `EdgeKVPutRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130183>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EdgeKVPutRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 命名空间名称。
    #[builder(into)]
    pub namespace: String,
    /// 键名，长度为 1-512 个字符，支持合法 UTF-8 字符。
    #[builder(into)]
    pub key: String,
    /// 键值。不能为空，最大支持 1 MB。支持存储字符串数据。
    #[builder(into)]
    pub value: String,
    /// 键值对的过期时间，绝对时间，单位为秒，表示从 1970 年 1 月 1 日 00:00:00（UTC）起经过的秒数（即 Unix 时间戳）。取值必须大于等于当前时间 60，即过期时间距当前至少
    /// 60 秒。当 Expiration 与 ExpirationTTL 同时填写时，以 ExpirationTTL 为准；当两者均不填写时，键值对永不过期。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expiration: Option<i64>,
    /// 键值对的存活时长，相对时间，单位为秒，表示数据将在写入后经过指定秒数过期。取值范围：大于等于 60。当 Expiration 与 ExpirationTTL 同时填写时，以
    /// ExpirationTTL 为准；当两者均不填写时，键值对永不过期。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expiration_ttl: Option<i64>,
}

/// KV 命名空间信息，包含命名空间的基本属性、存储容量使用情况以及被引用关系。KV 命名空间是边缘函数存储键值对数据的容器，可在边缘函数中通过绑定方式进行读写操作。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KVNamespace {
    /// 命名空间名称。在同站点下具有唯一性。
    pub namespace: Option<String>,
    /// 命名空间描述。创建时填写的备注信息，用于说明命名空间的用途或业务含义。最大支持 256 个字符。
    pub remark: Option<String>,
    /// KV 存储空间可用容量，单位为字节（Byte）。表示该命名空间可存储数据的最大容量上限，当前默认为 1 GB。
    pub capacity: Option<i64>,
    /// KV 存储空间已用容量，单位为字节（Byte）。表示该命名空间当前已使用的存储空间大小。
    pub capacity_used: Option<i64>,
    /// 命名空间被引用实例的列表。展示当前命名空间被哪些边缘函数实例引用，以及引用的站点信息。若未被引用，则返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub references: Vec<ComponentReference>,
    /// 命名空间的创建时间，遵循 ISO 8601 标准，格式为 YYYY-MM-DDThh:mm:ssZ（UTC 时间）。
    pub created_on: Option<String>,
    /// 命名空间的最后修改时间，遵循 ISO 8601 标准，格式为 YYYY-MM-DDThh:mm:ssZ（UTC 时间）。
    pub modified_on: Option<String>,
}

/// KV 键值对数据，包含键名、键值和过期时间信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KeyValuePair {
    /// 键名。每个键名不能为空，长度为 1-512 个字符，支持合法 UTF-8 字符。
    pub key: Option<String>,
    /// 键值。入参时不能为空，最大支持 1 MB。出参时若键不存在，则返回空字符串。
    pub value: Option<String>,
    /// 过期时间，遵循 ISO 8601 标准，格式为 YYYY-MM-DDThh:mm:ssZ（UTC 时间）。出参时若为空字符串，表示该键值对永不过期。
    pub expiration: Option<String>,
}

/// `ModifyEdgeKVNamespaceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/130182>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyEdgeKVNamespaceRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 命名空间名称。
    #[builder(into)]
    pub namespace: String,
    /// 命名空间描述。用于说明命名空间的用途或业务含义。最大支持 256 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
}
