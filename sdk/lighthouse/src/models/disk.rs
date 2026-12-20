//! 云硬盘相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AttachDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66096>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AttachDisksRequest {
    /// 云硬盘ID列表。每次批量请求云硬盘的上限为 100。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。
    #[builder(into)]
    pub disk_ids: Vec<String>,
    /// 实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/product/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 自动续费标识。取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费。 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费，用户需要手动续费。
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不自动续费，且不通知。
    /// 默认取值：NOTIFY_AND_MANUAL_RENEW。若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，云盘到期后将按月自动续费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_flag: Option<String>,
}

/// 自动挂载并初始化该数据盘。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AutoMountConfiguration {
    /// 待挂载的实例ID。指定的实例必须与指定的数据盘处于同一可用区，实例状态必须处于“运行中”状态，且实例必须支持[自动化助手](https://cloud.tencent.com/document/product/1340/50752)。
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 实例内的挂载点。仅Linux操作系统的实例可传入该参数, 不传则默认挂载在“/data/disk”路径下。
    #[builder(into)]
    pub mount_point: Option<String>,
    /// 文件系统类型。取值: “ext4”、“xfs”。仅Linux操作系统的实例可传入该参数, 不传则默认为“ext4”。
    #[builder(into)]
    pub file_system_type: Option<String>,
}

/// `CreateDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/90853>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDisksRequest {
    /// 可用区。可通过[DescribeZones](https://cloud.tencent.com/document/product/1207/57513)返回值中的Zone获取。
    #[builder(into)]
    pub zone: String,
    /// 云硬盘大小, 单位: GB。
    #[builder(into)]
    pub disk_size: i64,
    /// 云硬盘介质类型。取值: "CLOUD_PREMIUM"(高性能云盘), "CLOUD_SSD"(SSD云硬盘)。
    #[builder(into)]
    pub disk_type: String,
    /// 云硬盘包年包月相关参数设置。
    #[builder(into)]
    pub disk_charge_prepaid: DiskChargePrepaid,
    /// 云硬盘名称。最大长度60。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_name: Option<String>,
    /// 云硬盘个数。取值范围: \[1, 30\]。默认值: 1。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_count: Option<i64>,
    /// 指定云硬盘备份点配额，取值范围: \[0, 500\]。不传时默认为不带备份点配额。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_backup_quota: Option<i64>,
    /// 是否自动使用代金券。默认不使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_voucher: Option<bool>,
    /// 自动挂载并初始化数据盘。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_mount_configuration: Option<AutoMountConfiguration>,
    /// 标签键和标签值。 如果指定多个标签，则会为指定资源同时创建并绑定该多个标签。 同一个资源上的同一个标签键只能对应一个标签值。如果您尝试添加已有标签键，则对应的标签值会更新为新值。
    /// 如果标签不存在会为您自动创建标签。 数组最多支持10个元素。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateDisksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/90853>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDisksResponse {
    /// 当通过本接口来创建云硬盘时会返回该参数，表示一个或多个云硬盘ID。返回云硬盘ID列表并不代表云硬盘创建成功。 可根据 [DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)
    /// 接口查询返回的DiskSet中对应云硬盘的ID的状态来判断创建是否完成；如果云硬盘状态由“PENDING”变为“UNATTACHED”或“ATTACHED”，则为创建成功。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_id_set: Vec<String>,
}

/// `DescribeDiskConfigsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66095>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDiskConfigsRequest {
    /// 过滤器列表。 zone 按照【可用区】进行过滤。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeDiskConfigsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66095>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDiskConfigsResponse {
    /// 云硬盘配置列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_config_set: Vec<DiskConfig>,
}

/// `DescribeDiskDiscountRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66094>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDiskDiscountRequest {
    /// 云硬盘类型, 取值范围: CLOUD_PREMIUM: 高性能云硬盘，CLOUD_SSD: SSD云硬盘
    #[builder(into)]
    pub disk_type: String,
    /// 云硬盘大小, 单位: GB。
    #[builder(into)]
    pub disk_size: i64,
    /// 指定云硬盘备份点配额，不传时默认为不带备份点配额。目前只支持不带或设置\[0 – 500\]个云硬盘备份点配额。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_backup_quota: Option<i64>,
}

/// `DescribeDiskDiscountResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66094>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDiskDiscountResponse {
    /// 币种：CNY人民币，USD 美元。
    pub currency: Option<String>,
    /// 折扣梯度详情，每个梯度包含的信息有：时长，折扣数，总价，折扣价，折扣详情（用户折扣、官网折扣、最终折扣）。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub discount_detail: Vec<DiscountDetail>,
}

/// `DescribeDisksDeniedActionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66092>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDisksDeniedActionsRequest {
    /// 云硬盘ID列表。每次批量请求云硬盘的上限为 100。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。
    #[builder(into)]
    pub disk_ids: Vec<String>,
}

/// `DescribeDisksDeniedActionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66092>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDisksDeniedActionsResponse {
    /// 云硬盘操作限制列表详细信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_denied_action_set: Vec<DiskDeniedActions>,
}

/// `DescribeDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66093>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDisksRequest {
    /// 云硬盘ID列表。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值字段KeyPairSet获取。列表长度最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_ids: Option<Vec<String>>,
    /// 过滤器列表。 disk-id 按照【云硬盘 ID】进行过滤。 类型：String 必选：否 instance-id 按照【实例ID】进行过滤。 类型：String 必选：否 disk-name
    /// 按照【云硬盘名称】进行过滤。 类型：String 必选：否 zone 按照【可用区】进行过滤。 类型：String 必选：否 disk-usage 按照【云硬盘类型】进行过滤。
    /// 类型：String 必选：否 取值：SYSTEM_DISK（系统盘）或 DATA_DISK（数据盘） disk-state 按照【云硬盘状态】进行过滤。 类型：String 必选：否
    /// 取值：参考数据结构[Disk](https://cloud.tencent.com/document/api/1207/47576#Disk)中DiskState取值。 tag-key 按照【标签键】进行过滤。 类型：String 必选：否 tag-value 按照【标签值】进行过滤。 类型：String
    /// 必选：否 tag:tag-key 按照【标签键值对】进行过滤。 tag-key使用具体的标签键进行替换。 每次请求的 Filters 的上限为 10，Filter.Values 的上限为
    /// 100。参数不支持同时指定 DiskIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 返回数量，默认为20，最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 云硬盘列表排序的依据字段。取值范围："CREATED_TIME"：依据云硬盘的创建时间排序。
    /// "EXPIRED_TIME"：依据云硬盘的到期时间排序。"DISK_SIZE"：依据云硬盘的大小排序。默认按云硬盘创建时间排序。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_field: Option<String>,
    /// 输出云硬盘列表的排列顺序。取值范围："ASC"：升序排列。 "DESC"：降序排列。默认按降序排列。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
}

/// `DescribeDisksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66093>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDisksResponse {
    /// 云硬盘信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_set: Vec<Disk>,
    /// 符合条件的云硬盘信息数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeDisksReturnableRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66091>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDisksReturnableRequest {
    /// 云硬盘ID列表。每次批量请求云硬盘的上限为 10。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_ids: Option<Vec<String>>,
    /// 返回数量，默认为20，最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认为0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeDisksReturnableResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66091>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDisksReturnableResponse {
    /// 可退还云硬盘详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_returnable_set: Vec<DiskReturnable>,
    /// 符合条件的云硬盘数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DetachDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66090>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DetachDisksRequest {
    /// 云硬盘ID列表。每次批量请求云硬盘的上限为 100。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。
    #[builder(into)]
    pub disk_ids: Vec<String>,
}

/// 云硬盘信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Disk {
    /// 云硬盘ID。
    pub disk_id: Option<String>,
    /// 实例ID。
    pub instance_id: Option<String>,
    /// 可用区。
    pub zone: Option<String>,
    /// 云硬盘名称。
    pub disk_name: Option<String>,
    /// 云硬盘类型。 枚举值： SYSTEM_DISK: 系统盘 DATA_DISK: 数据盘
    pub disk_usage: Option<String>,
    /// 云硬盘介质类型。 枚举值: CLOUD_BASIC: 普通云硬盘 CLOUD_PREMIUM: 高性能云硬盘 CLOUD_SSD: SSD云硬盘
    pub disk_type: Option<String>,
    /// 云硬盘付费类型。 PREPAID: 预付费 POSTPAID_BY_HOUR: 按小时后付费
    pub disk_charge_type: Option<String>,
    /// 云硬盘大小, 单位GB。
    pub disk_size: Option<i64>,
    /// 续费标识。
    pub renew_flag: Option<String>,
    /// 云硬盘状态，取值范围： PENDING：创建中。 UNATTACHED：待挂载。 ATTACHING：挂载中。 ATTACHED：已挂载。 DETACHING：卸载中。
    /// SHUTDOWN：已隔离。 CREATED_FAILED：创建失败。 TERMINATING：销毁中。 DELETING：删除中。 FREEZING：冻结中。
    pub disk_state: Option<String>,
    /// 云硬盘挂载状态。
    pub attached: Option<bool>,
    /// 是否随实例释放。
    pub delete_with_instance: Option<bool>,
    /// 上一次操作。
    pub latest_operation: Option<String>,
    /// 上一次操作状态。
    pub latest_operation_state: Option<String>,
    /// 上一次请求ID。
    pub latest_operation_request_id: Option<String>,
    /// 创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
    /// 到期时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub expired_time: Option<String>,
    /// 隔离时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub isolated_time: Option<String>,
    /// 云硬盘的已有备份点数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_backup_count: i64,
    /// 云硬盘的备份点配额数量。
    pub disk_backup_quota: Option<i64>,
    /// 云硬盘绑定的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// 云硬盘包年包月相关参数设置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiskChargePrepaid {
    /// 新购周期。 可选值：1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 24, 36, 48, 60。
    #[builder(into)]
    pub period: Option<i64>,
    /// 自动续费标识。取值范围： – NOTIFY_AND_AUTO_RENEW：通知过期且自动续费。 – NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费，用户需要手动续费。 –
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不自动续费，且不通知。
    /// 默认取值：NOTIFY_AND_MANUAL_RENEW。若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，云硬盘到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: Option<String>,
    /// 新购单位.。 可选值：m – 月。 默认值：m – 月。
    #[builder(into)]
    pub time_unit: Option<String>,
}

/// 云硬盘配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiskConfig {
    /// 可用区。
    pub zone: Option<String>,
    /// 云硬盘类型。枚举值如下： CLOUD_BASIC：普通云硬盘 CLOUD_PREMIUM：高性能云硬盘 CLOUD_SSD：SSD云硬盘
    pub disk_type: Option<String>,
    /// 云硬盘可售卖状态。
    pub disk_sales_state: Option<String>,
    /// 最大云硬盘大小。 单位：GB
    pub max_disk_size: Option<i64>,
    /// 最小云硬盘大小。 单位：GB
    pub min_disk_size: Option<i64>,
    /// 云硬盘步长。 单位：GB
    pub disk_step_size: Option<i64>,
}

/// 磁盘操作限制列表详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiskDeniedActions {
    /// 云硬盘ID。
    pub disk_id: Option<String>,
    /// 操作限制列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub denied_actions: Vec<DeniedAction>,
}

/// 云硬盘价格
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiskPrice {
    /// 云硬盘单价。
    pub original_disk_price: Option<f64>,
    /// 云硬盘总价。
    pub original_price: Option<f64>,
    /// 折扣。
    pub discount: Option<f64>,
    /// 折后总价。
    pub discount_price: Option<f64>,
    /// 计费项目明细列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_prices: Vec<DetailPrice>,
}

/// 可退还云硬盘详细信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiskReturnable {
    /// 云硬盘ID。
    pub disk_id: Option<String>,
    /// 云硬盘是否可退还。
    pub is_returnable: Option<bool>,
    /// 云硬盘退还失败错误码。
    pub return_fail_code: Option<i64>,
    /// 云硬盘退还失败错误信息。
    pub return_fail_message: Option<String>,
}

/// `InquirePriceCreateDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66089>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquirePriceCreateDisksRequest {
    /// 云硬盘大小, 单位: GB。
    #[builder(into)]
    pub disk_size: i64,
    /// 云硬盘介质类型。取值: "CLOUD_PREMIUM"(高性能云盘), "CLOUD_SSD"(SSD云硬盘)。
    #[builder(into)]
    pub disk_type: String,
    /// 新购云硬盘包年包月相关参数设置。
    #[builder(into)]
    pub disk_charge_prepaid: DiskChargePrepaid,
    /// 云硬盘个数, 默认值: 1。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_count: Option<i64>,
    /// 指定云硬盘备份点配额，不传时默认为不带备份点配额。 取值范围：0 到 500
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_backup_quota: Option<i64>,
}

/// `InquirePriceCreateDisksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66089>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquirePriceCreateDisksResponse {
    /// 云硬盘价格。
    pub disk_price: Option<DiskPrice>,
}

/// `InquirePriceRenewDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66088>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquirePriceRenewDisksRequest {
    /// 云硬盘ID列表。每次批量请求云硬盘的上限为 1。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。
    #[builder(into)]
    pub disk_ids: Vec<String>,
    /// 续费云硬盘包年包月相关参数设置。
    #[builder(into)]
    pub renew_disk_charge_prepaid: RenewDiskChargePrepaid,
}

/// `InquirePriceRenewDisksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66088>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquirePriceRenewDisksResponse {
    /// 云硬盘价格。
    pub disk_price: Option<DiskPrice>,
}

/// `IsolateDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/90904>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct IsolateDisksRequest {
    /// 云硬盘ID列表。一个或多个待操作的云硬盘ID。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。每次请求退还数据盘数量总计上限为20。
    #[builder(into)]
    pub disk_ids: Vec<String>,
}

/// `ModifyDisksAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66087>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDisksAttributeRequest {
    /// 云硬盘ID列表。每次批量请求云硬盘的上限为 100。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。
    #[builder(into)]
    pub disk_ids: Vec<String>,
    /// 云硬盘名称。
    #[builder(into)]
    pub disk_name: String,
}

/// `ModifyDisksBackupQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/104011>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDisksBackupQuotaRequest {
    /// 云硬盘ID列表，可通过[DescribeDisks](https://cloud.tencent.com/document/api/1207/66093)接口查询。列表最大长度为15。
    #[builder(into)]
    pub disk_ids: Vec<String>,
    /// 云硬盘备份点配额。取值范围: \[0, 500\]。调整后的配额必须大于等于已存在的备份点数量。
    #[builder(into)]
    pub disk_backup_quota: i64,
}

/// `ModifyDisksRenewFlagRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66086>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDisksRenewFlagRequest {
    /// 云硬盘ID列表。每次批量请求云硬盘的上限为 100。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。
    #[builder(into)]
    pub disk_ids: Vec<String>,
    /// 自动续费标识。取值范围： – NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 – NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费 –
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不通知过期不自动续费
    /// 若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，实例到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: String,
}

/// 续费云硬盘包年包月相关参数设置。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RenewDiskChargePrepaid {
    /// 续费周期。 单位：月。 取值范围: \[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 24, 36\]
    #[builder(into)]
    pub period: Option<i64>,
    /// 自动续费标识。 取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费，用户需要手动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不自动续费，且不通知
    /// 默认取值：NOTIFY_AND_MANUAL_RENEW。若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，云硬盘到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: Option<String>,
    /// 周期单位。取值范围：“m”(月)。默认值: "m"。
    #[builder(into)]
    pub time_unit: Option<String>,
    /// 当前实例到期时间。如“2018-01-01 00:00:00”。 指定该参数即可对齐云硬盘所挂载的实例到期时间。 该参数与Period必须指定其一，且不支持同时指定。
    /// 该参数值必须大于入参中云硬盘的过期时间。
    #[builder(into)]
    pub cur_instance_deadline: Option<String>,
}

/// `RenewDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/90903>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RenewDisksRequest {
    /// 云硬盘ID列表。一个或多个待操作的云硬盘ID。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。每次请求续费数据盘数量总计上限为50。
    #[builder(into)]
    pub disk_ids: Vec<String>,
    /// 续费云硬盘包年包月相关参数设置。
    #[builder(into)]
    pub renew_disk_charge_prepaid: RenewDiskChargePrepaid,
    /// 是否自动使用代金券。默认不使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_voucher: Option<bool>,
}

/// `ResizeDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/104010>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResizeDisksRequest {
    /// 云硬盘ID列表，可通过[DescribeDisks](https://cloud.tencent.com/document/api/1207/66093)接口查询。列表最大长度为15。
    #[builder(into)]
    pub disk_ids: Vec<String>,
    /// 扩容后的云硬盘大小。单位: GB。高性能云硬盘大小取值范围：\[10, 4000\] ,SSD云硬盘大小取值范围：\[20, 4000\]。扩容后的云硬盘大小必须大于当前云硬盘大小。
    #[builder(into)]
    pub disk_size: i64,
}

/// `TerminateDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66085>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TerminateDisksRequest {
    /// 云硬盘ID列表。可通过[DescribeDisks](https://cloud.tencent.com/document/product/1207/66093)接口返回值中的DiskId获取。 每次批量请求云硬盘的上限数量为100。
    #[builder(into)]
    pub disk_ids: Vec<String>,
}
