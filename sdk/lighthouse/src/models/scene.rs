//! 使用场景相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeAllScenesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/83513>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAllScenesRequest {
    /// 使用场景ID列表。可通过[DescribeAllScenes](https://cloud.tencent.com/document/product/1207/83513)接口返回值中的SceneId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scene_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeAllScenesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/83513>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAllScenesResponse {
    /// 使用场景详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub scene_info_set: Vec<SceneInfo>,
    /// 使用场景详细信息总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeScenesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/83512>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeScenesRequest {
    /// 使用场景ID列表。可通过[DescribeScenes](https://cloud.tencent.com/document/product/1207/83512)接口返回值中的SceneId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scene_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeScenesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/83512>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeScenesResponse {
    /// 使用场景列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub scene_set: Vec<Scene>,
    /// 使用场景总数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// 使用场景信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Scene {
    /// 使用场景Id
    pub scene_id: Option<String>,
    /// 使用场景展示名称
    pub display_name: Option<String>,
    /// 使用场景描述
    pub description: Option<String>,
}

/// 使用场景详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SceneInfo {
    /// 使用场景Id。
    pub scene_id: Option<String>,
    /// 使用场景展示名称。
    pub display_name: Option<String>,
    /// 使用场景描述信息。
    pub description: Option<String>,
}
