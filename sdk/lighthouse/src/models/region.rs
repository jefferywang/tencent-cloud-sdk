//! 地域相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeRegionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55555>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRegionsRequest {}

/// `DescribeRegionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55555>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRegionsResponse {
    /// 地域数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 地域信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub region_set: Vec<RegionInfo>,
}

/// `DescribeZonesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/57513>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeZonesRequest {
    /// 可用区列表排序的依据字段。取值范围： ZONE：依据可用区排序。
    /// INSTANCE_DISPLAY_LABEL：依据可用区展示标签排序，可用区展示标签包括：HIDDEN（隐藏）、NORMAL（普通）、SELECTED（默认选中），默认采用的升序排列为：\['HIDDEN',
    /// 'NORMAL', 'SELECTED'\]。 默认按可用区排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_field: Option<String>,
    /// 输出可用区列表的排列顺序。取值范围： ASC：升序排列。 DESC：降序排列。 默认按升序排列。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
}

/// `DescribeZonesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/57513>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeZonesResponse {
    /// 可用区数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 可用区详细信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub zone_info_set: Vec<ZoneInfo>,
}

/// 描述地域信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RegionInfo {
    /// 地域名称，例如，ap-guangzhou。
    pub region: Option<String>,
    /// 地域描述，例如，华南地区(广州)。
    pub region_name: Option<String>,
    /// 地域是否可用状态，取值仅为AVAILABLE（表示可用状态）。
    pub region_state: Option<String>,
    /// 是否中国大陆地域
    pub is_china_mainland: Option<bool>,
}

/// 可用区详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneInfo {
    /// 可用区
    pub zone: Option<String>,
    /// 可用区中文名称
    pub zone_name: Option<String>,
    /// 实例购买页可用区展示标签
    pub instance_display_label: Option<String>,
}
