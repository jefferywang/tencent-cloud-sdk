//! 镜像相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// 描述镜像实例信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlueprintInstance {
    /// 镜像信息。
    pub blueprint: Option<Blueprint>,
    /// 软件列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub software_set: Vec<Software>,
    /// 实例 ID。
    pub instance_id: Option<String>,
}

/// BlueprintPrice 自定义镜像的价格参数。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlueprintPrice {
    /// 镜像单价，原价。单位元。
    pub original_blueprint_price: Option<f64>,
    /// 镜像总价，原价。单位元。
    pub original_price: Option<f64>,
    /// 折扣。
    pub discount: Option<f64>,
    /// 镜像折扣后总价。单位元。
    pub discount_price: Option<f64>,
}

/// 镜像跨账号共享信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BlueprintShareAcrossAccountInfo {
    /// 镜像ID。
    pub blueprint_id: Option<String>,
    /// 镜像共享的账户ID。
    pub account_id: Option<String>,
    /// 镜像共享时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
}

/// `CancelShareBlueprintAcrossAccountsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/101339>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelShareBlueprintAcrossAccountsRequest {
    /// 镜像ID, 可以通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回的BlueprintId获取。
    #[builder(into)]
    pub blueprint_id: String,
    /// 接收共享镜像的[账号ID](https://cloud.tencent.com/document/product/213/4944#.E8.8E.B7.E5.8F.96.E4.B8.BB.E8.B4.A6.E5.8F.B7.E7.9A.84.E8.B4.A6.E5.8F.B7-id)列表。账号ID不同于QQ号，查询用户账号ID请查看账号信息中的账号ID栏。账号个数取值最大为10。
    #[builder(into)]
    pub account_ids: Vec<String>,
}

/// `CreateBlueprintRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54385>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateBlueprintRequest {
    /// 镜像名称。最大长度60。
    #[builder(into)]
    pub blueprint_name: String,
    /// 镜像描述。最大长度60。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 需要制作镜像的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/1207/47573) 接口返回值中的 InstanceId 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 是否执行强制关机以制作镜像。 取值范围： True：表示关机之后制作镜像 False：表示开机状态制作镜像 默认取值：True 开机状态制作镜像，可能导致部分数据未备份，影响数据安全。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_power_off: Option<bool>,
    /// 标签键和标签值。 如果指定多个标签，则会为指定资源同时创建并绑定该多个标签。 同一个资源上的同一个标签键只能对应一个标签值。如果您尝试添加已有标签键，则对应的标签值会更新为新值。
    /// 如果标签不存在会为您自动创建标签。 数组最多支持10个元素。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateBlueprintResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54385>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateBlueprintResponse {
    /// 自定义镜像ID。
    pub blueprint_id: Option<String>,
}

/// `DeleteBlueprintsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54384>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteBlueprintsRequest {
    /// 镜像ID列表。镜像ID，可通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回值中的BlueprintId获取。
    #[builder(into)]
    pub blueprint_ids: Vec<String>,
}

/// `DescribeBlueprintInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55532>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBlueprintInstancesRequest {
    /// 实例 ID 列表。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。 当前最多支持1个。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `DescribeBlueprintInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55532>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBlueprintInstancesResponse {
    /// 符合条件的镜像实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 镜像实例列表信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub blueprint_instance_set: Vec<BlueprintInstance>,
}

/// `DescribeBlueprintsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47689>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBlueprintsRequest {
    /// 镜像 ID 列表。可通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回值字段BlueprintSet获取。列表长度最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub blueprint_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤器列表。 blueprint-id 按照【镜像 ID】进行过滤。 类型：String 必选：否 镜像 ID ，可通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回值字段BlueprintSet获取。
    /// blueprint-type 按照【镜像类型】进行过滤。 取值：APP_OS（应用镜像
    /// ）；PURE_OS（系统镜像）；DOCKER（Docker容器镜像）；PRIVATE（自定义镜像）；SHARED（共享镜像）。 类型：String 必选：否 platform-type
    /// 按照【镜像平台类型】进行过滤。 取值： LINUX_UNIX（Linux/Unix系统）；WINDOWS（Windows 系统）。 类型：String 必选：否 blueprint-name
    /// 按照【镜像名称】进行过滤。 类型：String 必选：否 blueprint-state 按照【镜像状态】进行过滤。 类型：String 必选：否
    /// 镜像状态，可通过[数据结构Blueprint](https://cloud.tencent.com/document/api/1207/47576#Blueprint)中的BlueprintState来获取。 scene-id 按照【使用场景Id】进行过滤。 类型：String 必选：否 场景Id，可通过[查看使用场景列表](https://cloud.tencent.com/document/product/1207/83512)接口获取。 tag-key
    /// 按照【标签键】进行过滤。 类型：String 必选：否 tag-value 按照【标签值】进行过滤。 类型：String 必选：否 tag:tag-key 按照【标签键值对】进行过滤。
    /// tag-key使用具体的标签键进行替换。 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。参数不支持同时指定 BlueprintIds
    /// (可通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回值字段BlueprintSet获取BlueprintId)和 Filters 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeBlueprintsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47689>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBlueprintsResponse {
    /// 符合条件的镜像数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 镜像详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub blueprint_set: Vec<Blueprint>,
}

/// `DescribeBlueprintsShareAcrossAccountInfosRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/132389>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBlueprintsShareAcrossAccountInfosRequest {
    /// 镜像 ID 列表。可以通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回的BlueprintId获取。
    #[builder(into)]
    pub blueprint_ids: Vec<String>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤器列表。 account-id 按照【[账号 ID](https://console.cloud.tencent.com/developer)】进行过滤。 类型：String 必选：否 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 5。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeBlueprintsShareAcrossAccountInfosResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/132389>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBlueprintsShareAcrossAccountInfosResponse {
    /// 符合条件的镜像共享信息数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 镜像共享信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub blueprint_share_across_account_info_set: Vec<BlueprintShareAcrossAccountInfo>,
}

/// `DescribeImagesToShareRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122472>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeImagesToShareRequest {
    /// CVM镜像 ID 列表。可通过[DescribeImages](https://cloud.tencent.com/document/api/213/15715)接口返回值中的ImageId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤器列表。 image-id 按照【CVM镜像ID】进行过滤。 类型：String 必选：否 image-name 按照【CVM镜像名称】进行过滤。 类型：String 必选：否
    /// image-type 按照【CVM镜像类型】进行过滤。 类型：String 必选：否 取值范围： PRIVATE_IMAGE: 私有镜像 (本账户创建的镜像) PUBLIC_IMAGE:
    /// 公共镜像 (腾讯云官方镜像) SHARED_IMAGE: 共享镜像(其他账户共享给本账户的镜像) 。 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 5。
    /// 参数不可以同时指定ImageIds和Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeImagesToShareResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122472>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeImagesToShareResponse {
    /// 符合条件的镜像数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// CVM镜像详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_set: Vec<Image>,
}

/// 目标地域镜像信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DestinationRegionBlueprint {
    /// 目标地域。
    pub region: Option<String>,
    /// 目标地域镜像ID。
    pub blueprint_id: Option<String>,
}

/// CVM镜像信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Image {
    /// CVM镜像 ID ，是Image的唯一标识。
    pub image_id: Option<String>,
    /// 镜像名称。
    pub image_name: Option<String>,
    /// 镜像描述。
    pub image_description: Option<String>,
    /// 镜像大小。单位GB。
    pub image_size: Option<i64>,
    /// 镜像来源。 CREATE_IMAGE：自定义镜像 EXTERNAL_IMPORT：外部导入镜像
    pub image_source: Option<String>,
    /// 镜像分类 SystemImage：系统盘镜像 InstanceImage：整机镜像
    pub image_class: Option<String>,
    /// 镜像状态 CREATING:创建中 NORMAL:正常 CREATEFAILED:创建失败 USING:使用中 SYNCING:同步中 IMPORTING:导入中
    /// IMPORTFAILED:导入失败
    pub image_state: Option<String>,
    /// 镜像是否支持Cloudinit。
    pub is_support_cloudinit: Option<bool>,
    /// 镜像架构。
    pub architecture: Option<String>,
    /// 镜像操作系统。
    pub os_name: Option<String>,
    /// 镜像来源平台。
    pub platform: Option<String>,
    /// 镜像创建时间。
    pub created_time: Option<String>,
    /// 镜像是否可共享到轻量应用服务器。
    pub is_shareable: Option<bool>,
    /// 不可共享的原因。
    pub unshareable_reason: Option<String>,
}

/// `InquirePriceCreateBlueprintRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55531>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquirePriceCreateBlueprintRequest {
    /// 自定义镜像的个数。默认值为1。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub blueprint_count: Option<i64>,
}

/// `InquirePriceCreateBlueprintResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55531>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquirePriceCreateBlueprintResponse {
    /// 自定义镜像的价格参数。
    pub blueprint_price: Option<BlueprintPrice>,
}

/// `ModifyBlueprintAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54383>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyBlueprintAttributeRequest {
    /// 镜像 ID。可通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回值中的BlueprintId获取。
    #[builder(into)]
    pub blueprint_id: String,
    /// 设置新的镜像名称。最大长度60。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub blueprint_name: Option<String>,
    /// 设置新的镜像描述。最大长度60。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `ModifyImageSharePermissionRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyImageSharePermissionRequest {
    /// 镜像 ID。可通过[DescribeImages](https://cloud.tencent.com/document/api/213/15715)接口返回值中的ImageId获取。
    #[builder(into)]
    pub image_id: String,
    /// 共享属性，包括 SHARE，CANCEL。其中SHARE代表共享，CANCEL代表取消共享。
    #[builder(into)]
    pub permission: String,
}

/// `ModifyImageSharePermissionResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/122471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyImageSharePermissionResponse {
    /// CVM自定义镜像共享到轻量应用服务器后的镜像ID。
    pub blueprint_id: Option<String>,
}

/// `ShareBlueprintAcrossAccountsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/101338>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ShareBlueprintAcrossAccountsRequest {
    /// 镜像ID, 可以通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回的BlueprintId获取。
    #[builder(into)]
    pub blueprint_id: String,
    /// 接收共享镜像的[账号ID](https://cloud.tencent.com/document/product/213/4944#.E8.8E.B7.E5.8F.96.E4.B8.BB.E8.B4.A6.E5.8F.B7.E7.9A.84.E8.B4.A6.E5.8F.B7-id)列表。账号ID不同于QQ号，查询用户账号ID请查看账号信息中的账号ID栏。账号个数取值最大为10。
    #[builder(into)]
    pub account_ids: Vec<String>,
}

/// 描述镜像软件信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Software {
    /// 软件名称。
    pub name: Option<String>,
    /// 软件版本。
    pub version: Option<String>,
    /// 软件图片 URL。
    pub image_url: Option<String>,
    /// 软件安装目录。
    pub install_dir: Option<String>,
    /// 软件详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail_set: Vec<SoftwareDetail>,
}

/// 描述镜像软件详细信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SoftwareDetail {
    /// 软件的属性标识
    pub key: Option<String>,
    /// 软件的属性标识描述
    pub title: Option<String>,
    /// 软件的属性值
    pub value: Option<String>,
}

/// `SyncBlueprintRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/119880>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SyncBlueprintRequest {
    /// 镜像ID。
    #[builder(into)]
    pub blueprint_id: String,
    /// 同步镜像的目的地域列表。
    #[builder(into)]
    pub destination_regions: Vec<String>,
}

/// `SyncBlueprintResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/119880>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SyncBlueprintResponse {
    /// 目标地域镜像信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub destination_region_blueprint_set: Vec<DestinationRegionBlueprint>,
}
