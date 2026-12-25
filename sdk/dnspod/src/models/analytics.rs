//! 解析量统计相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeDomainAnalyticsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75753>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDomainAnalyticsRequest {
    /// 要查询解析量的域名。示例值：`example.com`
    #[builder(into)]
    pub domain: String,
    /// 查询的开始时间，格式：YYYY-MM-DD。示例值：`2022-06-08`
    #[builder(into)]
    pub start_date: String,
    /// 查询的结束时间，格式：YYYY-MM-DD。示例值：`2022-06-14`
    #[builder(into)]
    pub end_date: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。示例值：`1143114`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 解析量数据格式。枚举值：DATE：按天维度统计；HOUR：按小时维度统计。
    #[serde(rename = "DNSFormat", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_format: Option<String>,
}

/// `DescribeDomainAnalyticsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75753>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDomainAnalyticsResponse {
    /// 当前统计维度解析量小计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<DomainAnalyticsDetail>,
    /// 域名解析量统计查询信息
    pub info: Option<DomainAnalyticsInfo>,
    /// 域名别名解析量统计信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alias_data: Vec<DomainAliasAnalyticsItem>,
}

/// `DescribeResolveCountRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/121749>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResolveCountRequest {
    /// 要查询解析量的域名。示例值：`example.com`
    #[builder(into)]
    pub domain: String,
    /// 查询的开始时间，格式：YYYY-MM-DD，最多允许查询最近32天的数据。示例值：`2022-06-08`
    #[builder(into)]
    pub start_date: String,
    /// 查询的结束时间，格式：YYYY-MM-DD，最多允许查询最近32天的数据。示例值：`2022-06-14`
    #[builder(into)]
    pub end_date: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 数据统计格式。枚举值：minute：按十分钟维度统计数据；hour：按小时维度统计数据；day：按天维度统计数据。
    #[serde(rename = "DNSFormat", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_format: Option<String>,
}

/// `DescribeResolveCountResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/121749>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResolveCountResponse {
    /// 解析量明细
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<ResolveCountDataItem>,
    /// 解析量统计信息
    pub info: Option<ResolveCountInfo>,
    /// 别名解析量明细
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alias_data: Vec<ResolveCountAliasItem>,
}

/// `DescribeSubdomainAnalyticsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75752>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSubdomainAnalyticsRequest {
    /// 要查询解析量的域名。示例值：`dnspod.cn`
    #[builder(into)]
    pub domain: String,
    /// 查询的开始时间，格式：YYYY-MM-DD。示例值：`2024-12-30`
    #[builder(into)]
    pub start_date: String,
    /// 查询的结束时间，格式：YYYY-MM-DD。示例值：`2024-12-30`
    #[builder(into)]
    pub end_date: String,
    /// 域名 ID。参数 DomainId 优先级比参数 Domain 高，如果传递参数 DomainId 将忽略参数 Domain。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<u64>,
    /// 要查询解析量的子域名。示例值：`admin`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_domain: Option<String>,
    /// 解析量数据格式。枚举值：DATE：按天维度统计；HOUR：按小时维度统计。
    #[serde(rename = "DNSFormat", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_format: Option<String>,
}

/// `DescribeSubdomainAnalyticsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/75752>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSubdomainAnalyticsResponse {
    /// 当前统计维度解析量小计
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data: Vec<DomainAnalyticsDetail>,
    /// 子域名解析量统计查询信息
    pub info: Option<SubdomainAnalyticsInfo>,
    /// 子域名别名解析量统计信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub alias_data: Vec<SubdomainAliasAnalyticsItem>,
}
