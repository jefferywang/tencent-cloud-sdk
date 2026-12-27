//! 其他接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 金融围拢、独享集群详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CageInfoItem {
    /// 金融围拢 ID、独享集群 ID。
    pub cage_id: Option<String>,
    /// 可用区 ID。示例值：`300002`
    pub zone_id: Option<u64>,
    /// 金融围拢名称/独享集群名称。
    pub cage_name: Option<String>,
    /// 是否对外售卖。示例值：`ON`
    pub status: Option<String>,
    /// 后端支持围拢发货的设备类型，`normal`/`common`。
    pub device_type: Option<String>,
    /// 支持独享集群的可用区。示例值：`[300002]`
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub zone_ids: Vec<u64>,
}

/// `DescribeCageList` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/141408>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCageListRequest {
    /// 金融围拢 ID、或者独享集群 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cage_ids: Option<Vec<String>>,
    /// 金融围拢名称/独享集群名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cage_name: Option<String>,
    /// 本地专属集群所在可用区 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_id: Option<u64>,
    /// 查询本地专属集群列表的返回数量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeCageList` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/141408>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCageListResponse {
    /// 金融围拢、独享集群返回数量。
    pub total_count: Option<u64>,
    /// 金融围拢、独享集群详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<CageInfoItem>,
}
