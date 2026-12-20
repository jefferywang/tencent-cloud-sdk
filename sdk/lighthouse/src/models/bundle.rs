//! 套餐相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 镜像套餐详细信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlueprintBundle {
    /// 套餐ID。可以通过[DescribeBundles](https://cloud.tencent.com/document/product/1207/47575)接口返回的BundleId获取。
    pub bundle_id: Option<String>,
    /// 是否支持 Linux/Unix 平台。
    pub support_linux_unix_platform: Option<bool>,
    /// 是否支持 Windows 平台。
    pub support_windows_platform: Option<bool>,
    /// 套餐当前单位价格信息。
    pub price: Option<Price>,
    /// 套餐售卖状态,取值:‘AVAILABLE’(可用) , ‘SOLD_OUT’(售罄)。
    pub bundle_sales_state: Option<String>,
    /// 套餐类型。
    pub bundle_type: Option<String>,
    /// 套餐类型描述信息。
    pub bundle_type_description: Option<String>,
    /// 套餐类型权重。取值越小排序越靠前。
    pub bundle_type_priority: Option<i64>,
    /// 套餐展示标签。
    pub bundle_display_label: Option<String>,
    /// 支持人数。
    pub support_slot: Option<i64>,
    /// 内存大小，单位 GB。
    pub memory: Option<i64>,
    /// 系统盘类型。 取值范围： CLOUD_SSD：SSD 云硬盘 CLOUD_PREMIUM：高性能云硬盘
    pub system_disk_type: Option<String>,
    /// 系统盘大小。单位GB。
    pub system_disk_size: Option<i64>,
    /// 每月网络流量，单位 GB。
    pub monthly_traffic: Option<i64>,
    /// CPU 核数。
    pub cpu: Option<i64>,
    /// 峰值带宽，单位 Mbps。
    pub internet_max_bandwidth_out: Option<u64>,
    /// 网络计费类型。
    pub internet_charge_type: Option<String>,
    /// 流量是否无上限。
    pub traffic_unlimited: Option<bool>,
}

/// `DescribeBlueprintBundlesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/135327>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBlueprintBundlesRequest {
    /// 镜像ID。可以通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回的BlueprintId获取。当前仅支持传入镜像类型为游戏专区(“GAME_PORTAL”)的镜像Id。
    #[builder(into)]
    pub blueprint_id: String,
    /// 套餐ID列表。可以通过DescribeBlueprintBundles接口返回的BundleId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bundle_ids: Option<Vec<String>>,
    /// 返回数量，默认为 20，最大值为 100。关于Limit的更进一步介绍请参考 API 简介中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认为 0。关于Offset的更进一步介绍请参考 API 简介中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeBlueprintBundlesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/135327>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBlueprintBundlesResponse {
    /// 镜像套餐详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub blueprint_bundle_set: Vec<BlueprintBundle>,
    /// 符合要求的套餐总数，用于分页展示。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeBundleDiscountRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55627>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBundleDiscountRequest {
    /// 套餐 ID。可通过[DescribeBundles](https://cloud.tencent.com/document/product/1207/47575)接口返回值中的BundleId获取。
    #[builder(into)]
    pub bundle_id: String,
}

/// `DescribeBundleDiscountResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55627>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBundleDiscountResponse {
    /// 币种：CNY人民币，USD 美元。
    pub currency: Option<String>,
    /// 折扣梯度详情，每个梯度包含的信息有：时长，折扣数，总价，折扣价，折扣详情（用户折扣、官网折扣、最终折扣）。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub discount_detail: Vec<DiscountDetail>,
}

/// `DescribeBundlesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47575>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBundlesRequest {
    /// 套餐 ID 列表。每次请求批量套餐的上限为 100。可通过 DescribeBundles 接口返回值中的BundleId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub bundle_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。关于 Offset 的更进一步介绍请参考 API 简介 中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。关于 Limit 的更进一步介绍请参考 API 简介 中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤器列表。 bundle-id 按照【套餐 ID】进行过滤。类型：String必选：否 support-platform-type 按照【系统类型】进行过滤。取值：
    /// LINUX_UNIX(Linux/Unix系统) ;WINDOWS(Windows 系统)类型：String必选：否 bundle-type 按照
    /// 【套餐类型进行过滤】。取值：GENERAL_BUNDLE (通用型套餐); STORAGE_BUNDLE(存储型套餐);ENTERPRISE_BUNDLE(
    /// 企业型套餐);EXCLUSIVE_BUNDLE(专属型套餐);BEFAST_BUNDLE(蜂驰型套餐);STARTER_BUNDLE(入门型套餐);CAREFREE_BUNDLE(无忧型套餐);RAZOR_SPEED_BUNDLE(锐驰型套餐)类型：String必选：否
    /// bundle-state 按照【套餐状态】进行过滤。取值: ONLINE(在线); OFFLINE(下线);类型：String必选：否每次请求的 Filters 的上限为
    /// 10，Filter.Values 的上限为 5。参数不支持同时指定 BundleIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 可用区列表。默认为全部可用区。 可用区可通过接口 [DescribeZones](https://cloud.tencent.com/document/product/1207/57513) 查询
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zones: Option<Vec<String>>,
    /// 镜像ID。可以通过 DescribeBlueprints 接口返回的BlueprintId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub blueprint_id: Option<String>,
}

/// `DescribeBundlesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47575>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBundlesResponse {
    /// 套餐详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bundle_set: Vec<Bundle>,
    /// 符合要求的套餐总数，用于分页展示。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}
