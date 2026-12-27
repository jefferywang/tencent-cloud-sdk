//! 园区管理相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 存储地域信息
///
/// 被如下接口引用：DescribeStorageRegions。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StorageRegionInfo {
    /// 存储地域。示例值：`ap-chongqing`
    pub region: Option<String>,
    /// 存储地域描述信息。示例值：`重庆`
    pub description: Option<String>,
    /// 状态，是否开通，取值有：`opened`（已经开通）、`unopened`（未开通）。示例值：`opened`
    pub status: Option<String>,
    /// 是否默认的存储地域，true：是；false：否。示例值：`true`
    pub is_default: Option<bool>,
    /// 存储区域，取值有：`Chinese Mainland`（中国境内，不包含港澳台）、`Outside Chinese Mainland`（中国境外）。示例值：`Chinese Mainland`
    pub area: Option<String>,
}

/// `CreateStorageRegionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/72481>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateStorageRegionRequest {
    /// 待开通的存储地域，必须是系统支持的地域。取值参考：已支持地域列表。示例值：`ap-chongqing`
    #[builder(into)]
    pub storage_region: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeStorageRegionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/72480>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeStorageRegionsRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeStorageRegionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/72480>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeStorageRegionsResponse {
    /// 存储地域信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub storage_region_infos: Vec<StorageRegionInfo>,
}

/// `ModifyDefaultStorageRegionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/72479>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDefaultStorageRegionRequest {
    /// 默认的存储地域，必须是已经开通的地域（通过 DescribeStorageRegions 接口查询）。示例值：`ap-chongqing`
    #[builder(into)]
    pub storage_region: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}
