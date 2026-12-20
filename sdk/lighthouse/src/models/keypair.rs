//! 密钥相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AssociateInstancesKeyPairsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55544>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AssociateInstancesKeyPairsRequest {
    /// 密钥对 ID 列表，每次请求批量密钥对的上限为 100。可通过[DescribeKeyPairs](https://cloud.tencent.com/document/api/1207/55540)接口返回值中的KeyId获取。
    #[builder(into)]
    pub key_ids: Vec<String>,
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 绑定类型。可选值： ONLINE – 在线绑定，不需要关机。 OFFLINE – 离线绑定，会对实例进行关机。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub associate_type: Option<String>,
    /// 绑定的用户名。当 AssociateType 为 OFFLINE 时，不支持该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub username: Option<String>,
}

/// 密钥对关联的实例信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AssociatedInstanceInfo {
    /// 实例ID。
    pub instance_id: Option<String>,
    /// 密钥对绑定的用户。
    pub username: Option<String>,
}

/// `CreateKeyPairRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55543>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateKeyPairRequest {
    /// 密钥对名称，可由数字，字母和下划线组成，长度不超过 25 个字符。
    #[builder(into)]
    pub key_name: String,
    /// 标签键和标签值。 如果指定多个标签，则会为指定资源同时创建并绑定该多个标签。 同一个资源上的同一个标签键只能对应一个标签值。如果您尝试添加已有标签键，则对应的标签值会更新为新值。
    /// 如果标签不存在会为您自动创建标签。 数组最多支持10个元素。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateKeyPairResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55543>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateKeyPairResponse {
    /// 密钥对信息。
    pub key_pair: Option<KeyPair>,
}

/// `DeleteKeyPairsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55542>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteKeyPairsRequest {
    /// 密钥对 ID 列表，每次请求批量密钥对的上限为 10。可通过[DescribeKeyPairs](https://cloud.tencent.com/document/api/1207/55540)接口返回值中的KeyId获取。
    #[builder(into)]
    pub key_ids: Vec<String>,
}

/// `DescribeKeyPairsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55540>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKeyPairsRequest {
    /// 密钥对 ID 列表。可通过[DescribeKeyPairs](https://cloud.tencent.com/document/product/1207/55540)接口返回值字段KeyPairSet获取。列表长度最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤器列表。 key-id 按照【密钥对ID】进行过滤。 类型：String 必选：否 key-name 按照【密钥对名称】进行过滤（支持模糊匹配）。 类型：String 必选：否
    /// tag-key 按照【标签键】进行过滤。 类型：String 必选：否 tag-value 按照【标签值】进行过滤。 类型：String 必选：否 tag:tag-key
    /// 按照【标签键值对】进行过滤。 tag-key使用具体的标签键进行替换。 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 5。参数不支持同时指定 KeyIds
    /// 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeKeyPairsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55540>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeKeyPairsResponse {
    /// 符合条件的密钥对数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 密钥对详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub key_pair_set: Vec<KeyPair>,
}

/// `DisassociateInstancesKeyPairsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55539>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisassociateInstancesKeyPairsRequest {
    /// 密钥对 ID 列表，每次请求批量密钥对的上限为 100。可通过[DescribeKeyPairs](https://cloud.tencent.com/document/api/1207/55540)接口返回值中的KeyId获取。
    #[builder(into)]
    pub key_ids: Vec<String>,
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 解绑定类型。可选值： ONLINE – 在线解绑定，不需要关机。 OFFLINE – 离线解绑定，需要关机。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disassociate_type: Option<String>,
    /// 解绑定的用户名。当 DisassociateType 为 OFFLINE 时，不支持该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub username: Option<String>,
}

/// `ImportKeyPairRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55538>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportKeyPairRequest {
    /// 密钥对名称，可由数字，字母和下划线组成，长度不超过 25 个字符。
    #[builder(into)]
    pub key_name: String,
    /// 密钥对的公钥内容， OpenSSH RSA 格式。
    #[builder(into)]
    pub public_key: String,
    /// 标签键和标签值。 如果指定多个标签，则会为指定资源同时创建并绑定该多个标签。 同一个资源上的同一个标签键只能对应一个标签值。如果您尝试添加已有标签键，则对应的标签值会更新为新值。
    /// 如果标签不存在会为您自动创建标签。 数组最多支持10个元素。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `ImportKeyPairResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55538>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportKeyPairResponse {
    /// 密钥对 ID。
    pub key_id: Option<String>,
}

/// 描述密钥对信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KeyPair {
    /// 密钥对 ID ，是密钥对的唯一标识。
    pub key_id: Option<String>,
    /// 密钥对名称。
    pub key_name: Option<String>,
    /// 密钥对的纯文本公钥。
    pub public_key: Option<String>,
    /// 密钥对关联的实例 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub associated_instance_ids: Vec<String>,
    /// 密钥对关联的实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub associated_instance_set: Vec<AssociatedInstanceInfo>,
    /// 创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。格式为：YYYY-MM-DDThh:mm:ssZ
    pub created_time: Option<String>,
    /// 密钥对私钥。
    pub private_key: Option<String>,
    /// 密钥对绑定的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}
