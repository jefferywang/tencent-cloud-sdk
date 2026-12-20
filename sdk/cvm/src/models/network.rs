//! 网络相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeInstanceInternetBandwidthConfigsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15734>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceInternetBandwidthConfigsRequest {
    /// 待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeInstanceInternetBandwidthConfigsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15734>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceInternetBandwidthConfigsResponse {
    /// 带宽配置信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub internet_bandwidth_config_set: Vec<InternetBandwidthConfig>,
}

/// `DescribeInternetChargeTypeConfigsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15729>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInternetChargeTypeConfigsRequest {}

/// `DescribeInternetChargeTypeConfigsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15729>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInternetChargeTypeConfigsResponse {
    /// 网络计费类型配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub internet_charge_type_config_set: Vec<InternetChargeTypeConfig>,
}

/// `InquiryPriceResetInstancesInternetMaxBandwidthRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15732>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceResetInstancesInternetMaxBandwidthRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。当调整 `BANDWIDTH_PREPAID` 和
    /// `BANDWIDTH_POSTPAID_BY_HOUR` 计费方式的带宽时，只支持一个实例。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 公网出带宽配置。不同机型带宽上限范围不一致，具体限制详见带宽限制对账表。暂时只支持`InternetMaxBandwidthOut`参数。
    #[builder(into)]
    pub internet_accessible: InternetAccessible,
    /// 带宽生效的起始时间。格式：`YYYY-MM-DD`，例如：`2016-10-30`。起始时间不能早于当前时间。如果起始时间是今天则新设置的带宽立即生效。该参数只对包年包月带宽有效，其他模式带宽不支持该参数，否则接口会以相应错误码返回。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 带宽生效的终止时间。格式：`YYYY-MM-DD`，例如：`2016-10-30`。新设置的带宽的有效期包含终止时间此日期。终止时间不能晚于包年包月实例的到期时间。实例的到期时间可通过
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`ExpiredTime`获取。该参数只对包年包月带宽有效，其他模式带宽不支持该参数，否则接口会以相应错误码返回。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
}

/// `InquiryPriceResetInstancesInternetMaxBandwidthResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15732>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceResetInstancesInternetMaxBandwidthResponse {
    /// 该参数表示带宽调整为对应大小之后的价格。
    pub price: Option<Price>,
}

/// 描述了按带宽计费的相关信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InternetBandwidthConfig {
    /// 开始时间。按照`ISO8601`标准表示，并且使用`UTC`时间。格式为：`YYYY-MM-DDThh:mm:ssZ`。
    pub start_time: Option<String>,
    /// 结束时间。按照`ISO8601`标准表示，并且使用`UTC`时间。格式为：`YYYY-MM-DDThh:mm:ssZ`。
    pub end_time: Option<String>,
    /// 实例带宽信息。
    pub internet_accessible: Option<InternetAccessible>,
}

/// 描述了网络计费
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InternetChargeTypeConfig {
    /// 网络计费类型。取值范围： BANDWIDTH_PREPAID：预付费按带宽结算 TRAFFIC_POSTPAID_BY_HOUR：流量按小时后付费
    /// BANDWIDTH_POSTPAID_BY_HOUR：带宽按小时后付费 BANDWIDTH_PACKAGE：带宽包用户
    /// 默认取值：非带宽包用户默认与子机付费类型保持一致，比如子机付费类型为预付费，网络计费类型默认为预付费；子机付费类型为后付费，网络计费类型默认为后付费。
    pub internet_charge_type: Option<String>,
    /// 网络计费模式描述信息。
    pub description: Option<String>,
}

/// `ModifyInstancesVpcAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15750>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesVpcAttributeRequest {
    /// 待操作的实例ID数组。可通过 DescribeInstances 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 私有网络相关信息配置，通过该参数指定私有网络的ID，子网ID，私有网络ip等信息。
    /// 当指定私有网络ID和子网ID（子网必须在实例所在的可用区）与指定实例所在私有网络不一致时，会将实例迁移至指定的私有网络的子网下。 可通过 PrivateIpAddresses
    /// 指定私有网络子网IP，若需指定则所有已指定的实例均需要指定子网IP，此时 InstanceIds 与 PrivateIpAddresses 一一对应。 不指定
    /// PrivateIpAddresses 时随机分配私有网络子网IP。
    #[builder(into)]
    pub virtual_private_cloud: VirtualPrivateCloud,
    /// 是否对运行中的实例选择强制关机。默认为true。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_stop: Option<bool>,
    /// 是否保留主机名。 默认值：true
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reserve_host_name: Option<bool>,
}

/// `ResetInstancesInternetMaxBandwidthRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15721>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetInstancesInternetMaxBandwidthRequest {
    /// 一个或多个待操作的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/213/9388)接口返回值中的 `InstanceId` 获取。 每次请求批量实例的上限为100。当调整 `BANDWIDTH_PREPAID` 和
    /// `BANDWIDTH_POSTPAID_BY_HOUR` 计费方式的带宽时，只支持一个实例。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 公网出带宽配置。不同机型带宽上限范围不一致，具体限制详见带宽限制对账表。暂时只支持 `InternetMaxBandwidthOut` 参数。
    #[builder(into)]
    pub internet_accessible: InternetAccessible,
    /// 带宽生效的起始时间。格式：`YYYY-MM-DD`，例如：`2016-10-30`。起始时间不能早于当前时间。如果起始时间是今天则新设置的带宽立即生效。该参数只对包年包月带宽有效，其他模式带宽不支持该参数，否则接口会以相应错误码返回。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 带宽生效的终止时间。格式： `YYYY-MM-DD` ，例如：`2016-10-30`
    /// 。新设置的带宽的有效期包含终止时间此日期。终止时间不能晚于包年包月实例的到期时间。实例的到期时间可通过
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/9388)接口返回值中的`ExpiredTime`获取。该参数只对包年包月带宽有效，其他模式带宽不支持该参数，否则接口会以相应错误码返回。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
}
