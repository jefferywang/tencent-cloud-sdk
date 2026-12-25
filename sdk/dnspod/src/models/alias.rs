//! 域名别名相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `CreateDomainAliasRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56183>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDomainAliasRequest {
    /// 域名别名。示例值：`cc.cc`
    #[builder(into)]
    pub domain_alias: String,
    /// 域名。示例值：`myfm.cc`
    #[builder(into)]
    pub domain: String,
    /// 域名ID，参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `CreateDomainAliasResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56183>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDomainAliasResponse {
    /// 域名别名ID。示例值：`11`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain_alias_id: u64,
}

/// `DeleteDomainAliasRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56177>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDomainAliasRequest {
    /// 域名别名ID。可以通过接口DescribeDomainAliasList查到所有的域名别名列表以及对应的ID。示例值：`14564`
    pub domain_alias_id: u64,
    /// 域名。示例值：`myfm.cc`
    #[builder(into)]
    pub domain: String,
    /// 域名ID，参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainAliasListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/65766>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainAliasListRequest {
    /// 域名。示例值：`myfm.cc`
    #[builder(into)]
    pub domain: String,
    /// 域名ID，参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
}

/// `DescribeDomainAliasListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/65766>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainAliasListResponse {
    /// 域名别名列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain_alias_list: Vec<DomainAliasInfo>,
}
