//! 别称域名相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 别称域名信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AliasDomain {
    /// 别称域名名称。
    pub alias_name: Option<String>,
    /// 站点 ID。
    pub zone_id: Option<String>,
    /// 目标域名名称。
    pub target_name: Option<String>,
    /// 别称域名状态，取值有： active：已生效； pending：部署中； conflict：被找回。 stop：已停用；
    pub status: Option<String>,
    /// 封禁模式，取值有： 0：未封禁； 11：合规封禁； 14：未备案封禁。
    pub forbid_mode: Option<i64>,
    /// 别称域名创建时间。
    pub created_on: Option<String>,
    /// 别称域名修改时间。
    pub modified_on: Option<String>,
}

/// `CreateAliasDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/81247>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAliasDomainRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 别称域名名称。
    #[builder(into)]
    pub alias_name: String,
    /// 目标域名名称。
    #[builder(into)]
    pub target_name: String,
    /// 证书配置，取值有： none：不配置； hosting：SSL托管证书。 默认取值为 none。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cert_type: Option<String>,
    /// 当 CertType 取值为 hosting 时需填入相应证书 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cert_id: Option<Vec<String>>,
}

/// `DeleteAliasDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/81246>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAliasDomainRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 待删除别称域名名称。如果为空，则不执行删除操作。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias_names: Option<Vec<String>>,
}

/// `DescribeAliasDomainsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/81245>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAliasDomainsRequest {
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
    /// 过滤条件，Filters.Values的上限为20。详细的过滤条件如下： target-name：目标域名名称进行过滤； alias-name：按照别称域名名称进行过滤。
    /// 模糊查询时仅支持过滤字段名为 alias-name。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<AdvancedFilter>>,
}

/// `DescribeAliasDomainsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/81245>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAliasDomainsResponse {
    /// 符合条件的别称域名个数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 别称域名详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alias_domains: Vec<AliasDomain>,
}

/// `ModifyAliasDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/81244>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAliasDomainRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 别称域名名称。
    #[builder(into)]
    pub alias_name: String,
    /// 目标域名名称。
    #[builder(into)]
    pub target_name: String,
    /// 证书配置，取值有： none：不配置； hosting：SSL托管证书； apply：申请免费证书。 不填写保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cert_type: Option<String>,
    /// 当 CertType 取值为 hosting 时填入相应证书 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cert_id: Option<Vec<String>>,
}

/// `ModifyAliasDomainStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/81243>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAliasDomainStatusRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 别称域名状态，取值有： false：开启别称域名； true：关闭别称域名。
    #[builder(into)]
    pub paused: bool,
    /// 待修改状态的别称域名名称。如果为空，则不执行修改状态操作。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias_names: Option<Vec<String>>,
}
