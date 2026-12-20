//! 地域相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeRegionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15708>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRegionsRequest {}

/// `DescribeRegionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15708>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRegionsResponse {
    /// 地域数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 地域列表信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub region_set: Vec<RegionInfo>,
}

/// `DescribeZonesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15707>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeZonesRequest {}

/// `DescribeZonesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15707>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeZonesResponse {
    /// 可用区数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 可用区列表信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub zone_set: Vec<ZoneInfo>,
}

/// 地域信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RegionInfo {
    /// 地域名称，例如，ap-guangzhou
    pub region: Option<String>,
    /// 地域描述，例如，华南地区(广州)
    pub region_name: Option<String>,
    /// 地域是否可用状态
    pub region_state: Option<String>,
}

/// 可用区信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneInfo {
    /// 可用区名称，例如，ap-guangzhou-3 全网可用区名称如下： ap-chongqing-1 ap-seoul-1 ap-seoul-2 ap-chengdu-1
    /// ap-chengdu-2 ap-hongkong-1（售罄） ap-hongkong-2 ap-hongkong-3 ap-shenzhen-fsi-1 ap-shenzhen-fsi-2
    /// ap-shenzhen-fsi-3（售罄） ap-guangzhou-1（售罄） ap-guangzhou-2（售罄） ap-guangzhou-3 ap-guangzhou-4
    /// ap-guangzhou-6 ap-guangzhou-7 ap-tokyo-1 ap-tokyo-2 ap-singapore-1 ap-singapore-2 ap-singapore-3
    /// ap-singapore-4 ap-shanghai-fsi-2 ap-shanghai-fsi-3 ap-shanghai-fsi-4 ap-bangkok-1 ap-bangkok-2
    /// ap-shanghai-2 ap-shanghai-3 ap-shanghai-4 ap-shanghai-5 ap-shanghai-8 ap-mumbai-1 ap-mumbai-2
    /// ap-beijing-1（售罄） ap-beijing-3 ap-beijing-4 ap-beijing-5 ap-beijing-6 ap-beijing-7
    /// na-siliconvalley-1 na-siliconvalley-2 eu-frankfurt-1 eu-frankfurt-2 na-ashburn-1 na-ashburn-2
    /// ap-nanjing-1 ap-nanjing-2 ap-nanjing-3 sa-saopaulo-1 ap-jakarta-1 ap-jakarta-2
    pub zone: Option<String>,
    /// 可用区描述，例如，广州三区
    pub zone_name: Option<String>,
    /// 可用区ID
    pub zone_id: Option<String>,
    /// 可用区状态，包含AVAILABLE和UNAVAILABLE。AVAILABLE代表可用，UNAVAILABLE代表不可用。
    pub zone_state: Option<String>,
}
