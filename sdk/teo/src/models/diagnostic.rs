//! 诊断工具相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeIPRegionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/102227>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeIPRegionRequest {
    /// 待查询的 IP 列表，支持 IPV4 和 IPV6，最大可查询 100 条。
    #[builder(into)]
    #[serde(rename = "IPs")]
    pub ips: Vec<String>,
}

/// `DescribeIPRegionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/102227>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeIPRegionResponse {
    /// IP 归属信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ip_region_info: Vec<IPRegionInfo>,
}

/// IP 归属信息查询
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPRegionInfo {
    /// IP 地址，IPV4 或 IPV6。
    pub ip: Option<String>,
    /// IP 是否属于 EdgeOne 节点，取值有： yes：该 IP 属于 EdgeOne 节点； no：该 IP 不属于 EdgeOne 节点。
    pub is_edge_one_ip: Option<String>,
}
