//! 专用宿主机相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

#[allow(unused_imports)]
use super::common::*;

/// `AllocateHostsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/16473>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AllocateHostsRequest {
    /// 实例所在的位置。通过该参数可以指定实例所属可用区，所属项目等属性。
    #[builder(into)]
    pub placement: Placement,
    /// 用于保证请求幂等性的字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。若指定实例的付费模式为预付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_charge_prepaid: Option<ChargePrepaid>,
    /// 实例计费类型。目前仅支持：PREPAID（预付费，即包年包月模式），默认为：'PREPAID'。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_charge_type: Option<String>,
    /// CDH实例机型，默认为：'HS1'。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_type: Option<String>,
    /// 购买CDH实例数量，默认为：1。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_count: Option<u64>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的资源实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
}

/// `AllocateHostsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/16473>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AllocateHostsResponse {
    /// 新创建云子机的实例ID列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub host_id_set: Vec<String>,
}

/// 描述预付费模式，即包年包月相关参数。包括购买时长和自动续费逻辑等。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ChargePrepaid {
    /// 购买实例的时长，单位：月。取值范围：1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 24, 36。
    #[builder(into)]
    pub period: Option<u64>,
    /// 自动续费标识。取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不通知过期不自动续费
    /// 默认取值：NOTIFY_AND_AUTO_RENEW。若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，实例到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: Option<String>,
}

/// `DescribeHostsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/16474>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostsRequest {
    /// zone 按照【 可用区 】进行过滤。可用区形如：ap-guangzhou-6。 类型：String 必选：否 可选项： 可用区列表 project-id 按照【 项目ID
    /// 】进行过滤，可通过调用[DescribeProject](https://cloud.tencent.com/document/api/651/78725)查询已创建的项目列表或登录[控制台](https://console.cloud.tencent.com/cvm/index)进行查看；也可以调用[AddProject](https://cloud.tencent.com/document/api/651/81952)创建新的项目。项目ID形如：1002189。 类型：Integer 必选：否 host-id 按照【
    /// [CDH](https://cloud.tencent.com/document/product/416) ID 】进行过滤。[CDH](https://cloud.tencent.com/document/product/416) ID形如：host-xxxxxxxx。 类型：String 必选：否 host-name 按照【 CDH实例名称 】进行过滤。 类型：String 必选：否
    /// host-state 按照【 CDH实例状态 】进行过滤。（PENDING：创建中 | LAUNCH_FAILURE：创建失败 | RUNNING：运行中 | EXPIRED：已过期）
    /// 类型：String 必选：否 host-type 按照【 CDH机型 】进行过滤。 类型：String 必选：否 tag-key 按照【 标签键 】进行过滤。 类型：String 必选：否
    /// tag-value 按照【 标签值 】进行过滤。 类型：String 必选：否 tag:tag-key 按照【 标签键值对 】进行过滤。tag-key使用具体的标签键进行替换。使用请参考示例。
    /// 每次请求的`Filters`的上限为10，`Filter.Values`的上限为5。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeHostsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/16474>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostsResponse {
    /// 符合查询条件的cdh实例总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// cdh实例详细信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub host_set: Vec<HostItem>,
}

/// 专用宿主机实例详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostItem {
    /// 专用宿主机实例所在的位置。通过该参数可以指定实例所属可用区，所属项目等属性。
    pub placement: Option<Placement>,
    /// 专用宿主机实例ID
    pub host_id: Option<String>,
    /// 专用宿主机实例类型
    pub host_type: Option<String>,
    /// 专用宿主机实例名称
    pub host_name: Option<String>,
    /// 专用宿主机实例付费模式
    pub host_charge_type: Option<String>,
    /// 专用宿主机实例自动续费标记
    pub renew_flag: Option<String>,
    /// 专用宿主机实例创建时间
    pub created_time: Option<String>,
    /// 专用宿主机实例过期时间
    pub expired_time: Option<String>,
    /// 专用宿主机实例上已创建云子机的实例id列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_ids: Vec<String>,
    /// 专用宿主机实例状态
    pub host_state: Option<String>,
    /// 专用宿主机实例IP
    pub host_ip: Option<String>,
    /// 专用宿主机实例资源信息
    pub host_resource: Option<HostResource>,
    /// 专用宿主机所属的围笼ID。该字段仅对金融专区围笼内的专用宿主机有效。
    pub cage_id: Option<String>,
    /// 专用宿主机关联的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// cdh相关价格信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostPriceInfo {
    /// 描述了cdh实例相关的价格信息
    pub host_price: Option<ItemPrice>,
}

/// 专用宿主机实例的资源信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostResource {
    /// 专用宿主机实例总CPU核数
    pub cpu_total: Option<u64>,
    /// 专用宿主机实例可用CPU核数
    pub cpu_available: Option<u64>,
    /// 专用宿主机实例总内存大小（单位为:GiB）
    pub mem_total: Option<f64>,
    /// 专用宿主机实例可用内存大小（单位为:GiB）
    pub mem_available: Option<f64>,
    /// 专用宿主机实例总磁盘大小（单位为:GiB）
    pub disk_total: Option<u64>,
    /// 专用宿主机实例可用磁盘大小（单位为:GiB）
    pub disk_available: Option<u64>,
    /// 专用宿主机实例磁盘类型
    pub disk_type: Option<String>,
    /// 专用宿主机实例总GPU卡数
    pub gpu_total: Option<u64>,
    /// 专用宿主机实例可用GPU卡数
    pub gpu_available: Option<u64>,
    /// CDH 拥有者
    pub exclusive_owner: Option<String>,
}

/// `InquiryPriceRenewHostsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/84595>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceRenewHostsRequest {
    /// 一个或多个待操作的`CDH`实例`ID`。可通过[`DescribeHosts`](https://cloud.tencent.com/document/api/213/16474)接口返回值中的`HostId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub host_ids: Vec<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的续费时长、是否设置自动续费等属性。
    #[builder(into)]
    pub host_charge_prepaid: ChargePrepaid,
    /// 是否只预检此次请求。true：发送检查请求，不会创建实例。检查项包括是否填写了必需参数，请求格式，业务限制和云服务器库存。如果检查不通过，则返回对应错误码；如果检查通过，则返回RequestId.false（默认）：发送正常请求，通过检查后直接创建实例
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
}

/// `InquiryPriceRenewHostsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/84595>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceRenewHostsResponse {
    /// CDH实例续费价格信息
    pub price: Option<HostPriceInfo>,
}

/// `ModifyHostsAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/16475>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyHostsAttributeRequest {
    /// 一个或多个待操作的CDH实例ID。
    #[builder(into)]
    pub host_ids: Vec<String>,
    /// CDH实例显示名称。可任意命名，但不得超过60个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 自动续费标识。取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不通知过期不自动续费
    /// 若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，实例到期后将按月自动续费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_flag: Option<String>,
    /// 项目ID。项目可以使用 [AddProject](https://cloud.tencent.com/document/api/651/81952) 接口创建。可通过 [DescribeProjects](https://cloud.tencent.com/document/api/651/78725) 接口返回值中的`projectId`获取。后续使用 [DescribeHosts](https://cloud.tencent.com/document/api/213/16474) 接口查询实例时，项目ID可用于过滤结果。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub project_id: Option<u64>,
}

/// `RenewHostsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/16476>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RenewHostsRequest {
    /// 一个或多个待操作的CDH实例ID。每次请求的CDH实例的上限为100。
    #[builder(into)]
    pub host_ids: Vec<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。若指定实例的付费模式为预付费则该参数必传。
    #[builder(into)]
    pub host_charge_prepaid: ChargePrepaid,
}
