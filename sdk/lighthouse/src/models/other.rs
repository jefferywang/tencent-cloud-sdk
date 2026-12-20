//! 其他接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 数据盘价格
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DataDiskPrice {
    /// 云硬盘ID。
    pub disk_id: Option<String>,
    /// 云硬盘单价。 单位：元
    pub original_disk_price: Option<f64>,
    /// 云硬盘总价。 单位：元
    pub original_price: Option<f64>,
    /// 折扣。
    pub discount: Option<f64>,
    /// 折后总价。 单位：元
    pub discount_price: Option<f64>,
    /// 数据盘挂载的实例ID。
    pub instance_id: Option<String>,
}

/// `InquirePriceCreateInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55558>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquirePriceCreateInstancesRequest {
    /// 实例的套餐 ID。可以通过调用[DescribeBundles](https://cloud.tencent.com/document/api/1207/47575)接口获取。
    #[builder(into)]
    pub bundle_id: String,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。
    #[builder(into)]
    pub instance_charge_prepaid: InstanceChargePrepaid,
    /// 创建数量，默认为 1。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_count: Option<i64>,
    /// 应用镜像 ID，使用收费应用镜像时必填。可通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回值中的BlueprintId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub blueprint_id: Option<String>,
}

/// `InquirePriceCreateInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55558>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquirePriceCreateInstancesResponse {
    /// 询价信息。
    pub price: Option<Price>,
}

/// `InquirePriceRenewInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55557>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquirePriceRenewInstancesRequest {
    /// 待续费的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573 )接口返回值中的InstanceId获取。每次请求批量实例的上限为50。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。
    #[builder(into)]
    pub instance_charge_prepaid: InstanceChargePrepaid,
    /// 是否续费数据盘。默认值: false, 即不续费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_data_disk: Option<bool>,
    /// 数据盘是否对齐实例到期时间。默认值: false, 即不对齐。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub align_instance_expired_time: Option<bool>,
}

/// `InquirePriceRenewInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55557>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquirePriceRenewInstancesResponse {
    /// 询价信息。默认为列表中第一个实例的价格信息。
    pub price: Option<Price>,
    /// 数据盘价格信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data_disk_price_set: Vec<DataDiskPrice>,
    /// 待续费实例价格列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_price_detail_set: Vec<InstancePriceDetail>,
    /// 总计价格。
    pub total_price: Option<TotalPrice>,
}

/// 实例价格详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstancePriceDetail {
    /// 实例ID。
    pub instance_id: Option<String>,
    /// 询价信息。
    pub instance_price: Option<InstancePrice>,
    /// 折扣梯度详情，每个梯度包含的信息有：时长，折扣数，总价，折扣价，折扣详情（用户折扣、官网折扣、最终折扣）。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub discount_detail: Vec<DiscountDetail>,
}

/// 总计价格信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TotalPrice {
    /// 原始总计价格。 单位：元
    pub original_price: Option<f64>,
    /// 折扣总计价格。 单位：元
    pub discount_price: Option<f64>,
}
