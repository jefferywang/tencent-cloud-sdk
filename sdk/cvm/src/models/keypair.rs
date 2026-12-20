//! 密钥相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AssociateInstancesKeyPairsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15698>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AssociateInstancesKeyPairsRequest {
    /// 一个或多个待操作的实例ID，每次请求批量实例的上限为100。可以通过以下方式获取可用的实例ID： 通过登录[控制台](https://console.cloud.tencent.com/cvm/index)查询实例ID。 通过调用接口 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// ，取返回信息中的`InstanceId`获取实例ID。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 一个或多个待操作的密钥对ID，每次请求批量密钥对的上限为100。可以通过以下方式获取可用的密钥ID： 通过登录[控制台](https://console.cloud.tencent.com/cvm/sshkey)查询密钥ID。 通过调用接口 [DescribeKeyPairs](https://cloud.tencent.com/document/api/213/15699)
    /// ，取返回信息中的`KeyId`获取密钥对ID。
    #[builder(into)]
    pub key_ids: Vec<String>,
    /// 是否强制关机，默认值为 false。常规场景下，建议手动关机后绑定密钥。取值范围： true：先执行强制关机，再绑定密钥。 false：不执行强制关机，仅支持对已关机状态实例进行绑定操作。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_stop: Option<bool>,
}

/// `CreateKeyPairRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15702>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateKeyPairRequest {
    /// 密钥对名称，可由数字、字母和下划线组成，长度不超过25个字符。密钥对名称不能和已经存在的密钥对名称重复。
    #[builder(into)]
    pub key_name: String,
    /// 密钥对创建后所属的项目ID，ProjectId为0表示默认项目。 可以通过以下方式获取项目ID： 通过项目列表查询项目ID。 通过调用接口 [DescribeProjects](https://cloud.tencent.com/document/api/651/78725)，取返回信息中的`projectId
    /// `获取项目ID。
    #[builder(into)]
    pub project_id: i64,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到密钥对。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
}

/// `CreateKeyPairResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15702>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateKeyPairResponse {
    /// 密钥对信息。
    pub key_pair: Option<KeyPair>,
}

/// `DeleteKeyPairsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15700>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteKeyPairsRequest {
    /// 一个或多个待操作的密钥对ID。每次请求批量密钥对的上限为100。 可以通过以下方式获取可用的密钥ID： 通过登录[控制台](https://console.cloud.tencent.com/cvm/sshkey)查询密钥ID。 通过调用接口 [DescribeKeyPairs](https://cloud.tencent.com/document/api/213/15699) ，取返回信息中的 `KeyId`
    /// 获取密钥对ID。
    #[builder(into)]
    pub key_ids: Vec<String>,
}

/// `DescribeKeyPairsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15699>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKeyPairsRequest {
    /// 密钥对ID，密钥对ID形如：`skey-11112222`（此接口支持同时传入多个ID进行过滤。此参数的具体格式可参考 API [简介](https://cloud.tencent.com/document/api/213/15688)的 `id.N`
    /// 一节）。参数不支持同时指定 `KeyIds` 和 `Filters`。密钥对ID可以通过登录[控制台](https://console.cloud.tencent.com/cvm/index)查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_ids: Option<Vec<String>>,
    /// 过滤条件。 project-id – Integer – 是否必填：否 -（过滤条件）按照项目ID过滤。可以通过[项目列表](https://console.cloud.tencent.com/project)查询项目ID，或者调用接口
    /// [DescribeProjects](https://cloud.tencent.com/document/api/651/78725)，取返回信息中的projectId获取项目ID。 key-name – String – 是否必填：否 -（过滤条件）按照密钥对名称过滤。 tag-key – String –
    /// 是否必填：否 -（过滤条件）按照标签键过滤。 tag-value – String – 是否必填：否 -（过滤条件）按照标签值过滤。 tag:tag-key – String – 是否必填：否
    /// -（过滤条件）按照标签键值对过滤。tag-key使用具体的标签键进行替换。 参数不支持同时指定 `KeyIds` 和 `Filters`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为0。关于 `Offset` 的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于 `Limit` 的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeKeyPairsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15699>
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
/// 官方文档：<https://cloud.tencent.com/document/product/213/15697>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisassociateInstancesKeyPairsRequest {
    /// 一个或多个待操作的实例ID，每次请求批量实例的上限为100。 可以通过以下方式获取可用的实例ID： 通过登录[控制台](https://console.cloud.tencent.com/cvm/index)查询实例ID。 通过调用接口 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) ，取返回信息中的 InstanceId
    /// 获取实例ID。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 密钥对ID列表，列表长度上限为100。可以通过以下方式获取可用的密钥ID： 通过登录[控制台](https://console.cloud.tencent.com/cvm/sshkey)查询密钥ID。 通过调用接口 [DescribeKeyPairs](https://cloud.tencent.com/document/api/213/15699) ，取返回信息中的 KeyId 获取密钥对ID。
    #[builder(into)]
    pub key_ids: Vec<String>,
    /// 是否强制关机，默认值为 false。常规场景下，建议手动关机后解绑密钥。取值范围： true：先执行强制关机，再解绑密钥。 false：不执行强制关机，仅支持对已关机状态实例进行解绑操作。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_stop: Option<bool>,
}

/// `ImportKeyPairRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15703>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportKeyPairRequest {
    /// 密钥对名称，可由数字，字母和下划线组成，长度不超过25个字符。
    #[builder(into)]
    pub key_name: String,
    /// 密钥对创建后所属的[项目](https://cloud.tencent.com/document/product/378/10861)ID。 可以通过以下方式获取项目ID： 通过[项目列表](https://console.cloud.tencent.com/project)查询项目ID。 通过调用接口 [DescribeProjects](https://cloud.tencent.com/document/api/651/78725)，取返回信息中的 `projectId ` 获取项目ID。
    /// 如果是默认项目，直接填0就可以。
    #[builder(into)]
    pub project_id: i64,
    /// 密钥对的公钥内容，`OpenSSH RSA` 格式。
    #[builder(into)]
    pub public_key: String,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到密钥对。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
}

/// `ImportKeyPairResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15703>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportKeyPairResponse {
    /// 密钥对ID。
    pub key_id: Option<String>,
}

/// 描述密钥对信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KeyPair {
    /// 密钥对的`ID`，是密钥对的唯一标识。
    pub key_id: Option<String>,
    /// 密钥对名称。
    pub key_name: Option<String>,
    /// 密钥对所属的项目 `ID`，ProjectId 为 0 时表示默认项目。
    pub project_id: Option<i64>,
    /// 密钥对描述信息。
    pub description: Option<String>,
    /// 密钥对的纯文本公钥。
    pub public_key: Option<String>,
    /// 密钥对的纯文本私钥。腾讯云不会保管私钥，请用户自行妥善保存。
    pub private_key: Option<String>,
    /// 密钥关联的实例`ID`列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub associated_instance_ids: Vec<String>,
    /// 创建时间。按照`ISO8601`标准表示，并且使用`UTC`时间。格式为：`YYYY-MM-DDThh:mm:ssZ`。
    pub created_time: Option<String>,
    /// 密钥关联的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// `ModifyKeyPairAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15701>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyKeyPairAttributeRequest {
    /// 密钥对ID。可以通过以下方式获取可用的密钥 ID： 通过登录[控制台](https://console.cloud.tencent.com/cvm/sshkey)查询密钥 ID。 通过调用接口 [DescribeKeyPairs](https://cloud.tencent.com/document/api/213/9403) ，取返回信息中的 `KeyId` 获取密钥对 ID。
    #[builder(into)]
    pub key_id: String,
    /// 修改后的密钥对名称，可由数字，字母和下划线组成，长度不超过25个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_name: Option<String>,
    /// 修改后的密钥对描述信息。可任意命名，但不得超过60个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}
