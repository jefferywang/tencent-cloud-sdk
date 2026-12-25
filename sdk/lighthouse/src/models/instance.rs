//! 实例相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

#[allow(unused_imports)]
use super::common::*;

/// 挂载信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AttachDetail {
    /// 实例ID
    pub instance_id: Option<String>,
    /// 实例已挂载弹性云盘数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub attached_disk_count: i64,
    /// 可挂载弹性云盘数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub max_attach_count: i64,
}

/// 用户执行TAT命令的数据结构。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Command {
    /// Base64编码后的命令内容，长度不可超过64KB。
    #[builder(into)]
    pub content: Option<String>,
    /// 命令超时时间，默认60秒。取值范围\[1, 86400\]。
    #[builder(into)]
    pub timeout: Option<i64>,
    /// 命令执行路径，对于 SHELL 命令默认为 /root，对于 POWERSHELL 命令默认为 C:\Program Files\qcloud\tat_agent\workdir。
    #[builder(into)]
    pub working_directory: Option<String>,
    /// 在 Lighthouse 实例中执行命令的用户名称。 默认情况下，在 Linux 实例中以 root 用户执行命令；在Windows 实例中以 System 用户执行命令。
    #[builder(into)]
    pub username: Option<String>,
}

/// `CreateInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/69573>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateInstancesRequest {
    /// 套餐ID。可以通过调用 [DescribeBundles](https://cloud.tencent.com/document/api/1207/47575) 接口获取。
    #[builder(into)]
    pub bundle_id: String,
    /// 镜像ID。可以通过调用 [DescribeBlueprints](https://cloud.tencent.com/document/api/1207/47689) 接口获取。
    #[builder(into)]
    pub blueprint_id: String,
    /// 当前实例仅支持预付费模式，即包年包月相关参数设置，单位（月）。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。该参数必传。
    #[builder(into)]
    pub instance_charge_prepaid: InstanceChargePrepaid,
    /// 实例显示名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 购买实例数量。包年包月实例取值范围：\[1，30\]。默认取值：1。指定购买实例的数量不能超过用户所能购买的剩余配额数量
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_count: Option<u64>,
    /// 可用区列表。 不填此参数，表示为随机可用区。 可通过 DescribeZones 接口获取指定地域下的可用区列表信息
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zones: Option<Vec<String>>,
    /// 是否只预检此次请求。 true：发送检查请求，不会创建实例。检查项包括是否填写了必需参数，请求格式，业务限制和库存。 如果检查不通过，则返回对应错误码；
    /// 如果检查通过，则返回RequestId. false（默认）：发送正常请求，通过检查后直接创建实例
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 用于保证请求幂等性的字符串。该字符串由客户生成，需保证不同请求之间唯一，最大值不超过64个ASCII字符。若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 实例登录密码信息配置。默认缺失情况下代表用户选择实例创建后设置登录密码。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_configuration: Option<LoginConfiguration>,
    /// 要创建的容器配置列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub containers: Option<Vec<DockerContainerConfiguration>>,
    /// 是否自动使用代金券。默认不使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_voucher: Option<bool>,
    /// 防火墙模板ID。若不指定该参数，则使用默认防火墙策略。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub firewall_template_id: Option<String>,
    /// 标签键和标签值。 如果指定多个标签，则会为指定资源同时创建并绑定该多个标签。 同一个资源上的同一个标签键只能对应一个标签值。如果您尝试添加已有标签键，则对应的标签值会更新为新值。
    /// 如果标签不存在会为您自动创建标签。 数组最多支持10个元素。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 创建实例后自动执行的命令。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub init_command: Option<Command>,
    /// 主域名。 注意：域名指定后，仅支持购买一台实例（参数InstanceCount=1）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_name: Option<String>,
    /// 子域名。 注意：域名指定后，仅支持购买一台实例（参数InstanceCount=1）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subdomain: Option<String>,
}

/// `CreateInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/69573>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateInstancesResponse {
    /// 当通过本接口来创建实例时会返回该参数，表示一个或多个实例ID。返回实例ID列表并不代表实例创建成功。 可根据 DescribeInstances
    /// 接口查询返回的InstancesSet中对应实例的ID的状态来判断创建是否完成；如果实例状态由“启动中”变为“运行中”，则为创建成功。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_id_set: Vec<String>,
}

/// `DescribeInstanceVncUrlRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55553>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceVncUrlRequest {
    /// 实例 ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeInstanceVncUrlResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55553>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceVncUrlResponse {
    /// 实例的管理终端地址。
    pub instance_vnc_url: Option<String>,
}

/// `DescribeInstancesDeniedActionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55552>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesDeniedActionsRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `DescribeInstancesDeniedActionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55552>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesDeniedActionsResponse {
    /// 实例操作限制列表详细信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_denied_action_set: Vec<InstanceDeniedActions>,
}

/// `DescribeInstancesDiskNumRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66083>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesDiskNumRequest {
    /// 实例ID列表。每次请求批量实例的上限为 100。 可通过 DescribeInstances 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `DescribeInstancesDiskNumResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/66083>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesDiskNumResponse {
    /// 挂载信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub attach_detail_set: Vec<AttachDetail>,
    /// 挂载信息数量
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
}

/// `DescribeInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47573>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 过滤器列表。 instance-name 按照【实例名称】进行过滤。 类型：String 必选：否 private-ip-address 按照【实例主网卡的内网 IP】进行过滤。
    /// 类型：String 必选：否 public-ip-address 按照【实例主网卡的公网 IP】进行过滤。 类型：String 必选：否 zone 按照【可用区】进行过滤。 类型：String
    /// 必选：否 instance-state 按照【实例状态】进行过滤。 类型：String 必选：否 tag-key 按照【标签键】进行过滤。 类型：String 必选：否 tag-value
    /// 按照【标签值】进行过滤。 类型：String 必选：否 tag:tag-key 按照【标签键值对】进行过滤。 tag-key使用具体的标签键进行替换。 类型：String 必选：否
    /// bundle-id 按照【套餐 ID】进行过滤。 类型：String 必选：否 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。参数不支持同时指定
    /// InstanceIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为 0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 指定排序字段 。取值范围： "EXPIRED_TIME"：依据实例的到期时间排序。 不传入此字段时, 优先返回实例状态为“待回收”的实例, 其余实例以“创建时间”倒序返回。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_field: Option<String>,
    /// 输出实例列表的排列顺序。取值范围： "ASC"：升序排列。 "DESC"：降序排列。 默认按升序排序。当传入该字段时，必须指定OrderField。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
}

/// `DescribeInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47573>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesResponse {
    /// 符合条件的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 实例详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_set: Vec<Instance>,
}

/// `DescribeInstancesReturnableRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55551>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesReturnableRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInstancesReturnableResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55551>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesReturnableResponse {
    /// 符合条件的实例数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 可退还实例详细信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_returnable_set: Vec<InstanceReturnable>,
}

/// `DescribeInstancesTrafficPackagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/48681>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesTrafficPackagesRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInstancesTrafficPackagesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/48681>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesTrafficPackagesResponse {
    /// 符合条件的实例流量包详情数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 实例流量包详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_traffic_package_set: Vec<InstanceTrafficPackage>,
}

/// `DescribeModifyInstanceBundlesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55550>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeModifyInstanceBundlesRequest {
    /// 实例 ID。可通过 DescribeInstances 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 过滤器列表。 bundle-id 按照【套餐 ID】进行过滤。 类型：String 必选：否 可通过 DescribeBundles 接口返回值中的 BundleId 获取。
    /// support-platform-type 按照【系统类型】进行过滤。 取值： LINUX_UNIX（Linux/Unix系统）；WINDOWS（Windows 系统） 类型：String
    /// 必选：否 bundle-type 按照 【套餐类型进行过滤】。 取值：GENERAL_BUNDLE (通用型套餐);
    /// STORAGE_BUNDLE(存储型套餐);ENTERPRISE_BUNDLE(
    /// 企业型套餐);EXCLUSIVE_BUNDLE(专属型套餐);BEFAST_BUNDLE(蜂驰型套餐);STARTER_BUNDLE(入门型套餐);ECONOMY_BUNDLE(经济型套餐);RAZOR_SPEED_BUNDLE(锐驰型套餐)
    /// 类型：String 必选：否 bundle-state 按照【套餐状态】进行过滤。 取值: ‘ONLINE’(在线); ‘OFFLINE’(下线); 类型：String 必选：否 每次请求的
    /// Filters 的上限为 10，Filter.Values 的上限为 5。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为 0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeModifyInstanceBundlesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55550>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeModifyInstanceBundlesResponse {
    /// 符合条件的套餐数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 变更套餐详细信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub modify_bundle_set: Vec<ModifyBundle>,
}

/// `DescribeResetInstanceBlueprintsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55549>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResetInstanceBlueprintsRequest {
    /// 实例ID。可通过 DescribeInstances 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 偏移量，默认为 0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/product/1207/47578)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤器列表。 blueprint-id 按照【镜像 ID】进行过滤。 类型：String 必选：否 可通过 DescribeBlueprints 接口返回值中的 BlueprintId 获取。
    /// blueprint-type 按照【镜像类型】进行过滤。 取值： APP_OS（应用镜像 ）；PURE_OS（
    /// 系统镜像）；PRIVATE（自定义镜像）;DOCKER（Docker容器镜像）；SHARED（共享镜像）。 类型：String 必选：否 platform-type
    /// 按照【镜像平台类型】进行过滤。 取值： LINUX_UNIX（Linux/Unix系统）；WINDOWS（Windows 系统）。 类型：String 必选：否 blueprint-name
    /// 按照【镜像名称】进行过滤。 类型：String 必选：否 可通过 DescribeBlueprints 接口返回值中的 BlueprintName 获取。 blueprint-state
    /// 按照【镜像状态】进行过滤。 类型：String 必选：否 可通过 DescribeBlueprints 接口返回值中的 BlueprintState 获取。 每次请求的 Filters
    /// 的上限为 10，Filter.Values 的上限为 5。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeResetInstanceBlueprintsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55549>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResetInstanceBlueprintsResponse {
    /// 符合条件的镜像数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 镜像重置信息列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub reset_instance_blueprint_set: Vec<ResetInstanceBlueprint>,
}

/// 描述了实例信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Instance {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 套餐 ID。
    pub bundle_id: Option<String>,
    /// 镜像 ID。
    pub blueprint_id: Option<String>,
    /// 实例的 CPU 核数，单位：核。
    pub cpu: Option<i64>,
    /// 实例内存容量，单位：GB 。
    pub memory: Option<i64>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 实例计费模式。取值范围： PREPAID：表示预付费，即包年包月。
    pub instance_charge_type: Option<String>,
    /// 实例系统盘信息。
    pub system_disk: Option<SystemDisk>,
    /// 实例主网卡的内网 IP。 注意：此字段可能返回 空，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub private_addresses: Vec<String>,
    /// 实例主网卡的公网 IP。 注意：此字段可能返回 空，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub public_addresses: Vec<String>,
    /// 实例带宽信息。
    pub internet_accessible: Option<InternetAccessible>,
    /// 自动续费标识。取值范围： NOTIFY_AND_MANUAL_RENEW：表示通知即将过期，但不自动续费 NOTIFY_AND_AUTO_RENEW：表示通知即将过期，而且自动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不自动续费，且不通知。
    pub renew_flag: Option<String>,
    /// 实例登录设置。
    pub login_settings: Option<LoginSettings>,
    /// 实例状态。取值范围： PENDING：表示创建中 LAUNCH_FAILED：表示创建失败 RUNNING：表示运行中 STOPPED：表示关机 STARTING：表示开机中
    /// STOPPING：表示关机中 REBOOTING：表示重启中 SHUTDOWN：表示停止待销毁 TERMINATING：表示销毁中 DELETING：表示删除中 FREEZING：表示冻结中
    /// ENTER_RESCUE_MODE：表示进入救援模式中 RESCUE_MODE：表示救援模式 EXIT_RESCUE_MODE：表示退出救援模式中
    pub instance_state: Option<String>,
    /// 实例全局唯一 ID。
    pub uuid: Option<String>,
    /// 实例的最新操作。例：StopInstances、ResetInstance。注意：此字段可能返回 空值，表示取不到有效值。
    pub latest_operation: Option<String>,
    /// 实例的最新操作状态。取值范围： SUCCESS：表示操作成功 OPERATING：表示操作执行中 FAILED：表示操作失败 注意：此字段可能返回 空值，表示取不到有效值。
    pub latest_operation_state: Option<String>,
    /// 实例最新操作的唯一请求 ID。 注意：此字段可能返回 空值，表示取不到有效值。
    pub latest_operation_request_id: Option<String>,
    /// 实例最新操作的开始时间。
    pub latest_operation_started_time: Option<String>,
    /// 隔离时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub isolated_time: Option<String>,
    /// 创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
    /// 到期时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ 。
    pub expired_time: Option<String>,
    /// 操作系统平台类型，如 LINUX_UNIX、WINDOWS。
    pub platform_type: Option<String>,
    /// 操作系统平台。
    pub platform: Option<String>,
    /// 操作系统名称。
    pub os_name: Option<String>,
    /// 可用区。
    pub zone: Option<String>,
    /// 实例绑定的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 实例封禁状态。取值范围： NORMAL实例正常。 NETWORK_RESTRICT：网络封禁。
    pub instance_restrict_state: Option<String>,
    /// 描述实例是否支持IPv6。
    pub support_ipv6_detail: Option<SupportIpv6Detail>,
    /// 公网IPv6地址列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub public_ipv6_addresses: Vec<String>,
    /// 创建实例后自动执行TAT命令的调用ID。
    pub init_invocation_id: Option<String>,
    /// 实例违规详情。
    pub instance_violation_detail: Option<InstanceViolationDetail>,
}

/// 实例操作限制列表。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceDeniedActions {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 操作限制列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub denied_actions: Vec<DeniedAction>,
}

/// 实例可退还信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceReturnable {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 实例是否可退还。
    pub is_returnable: Option<bool>,
    /// 实例退还失败错误码。取值: 0: 可以退还 1: 资源已退货。 2: 资源已到期 3: 资源购买超过5天不支持退款 4: 非预付费资源不支持退款 8: 退货数量超出限额 9:
    /// 涉及活动订单不支持退款 10: 资源不支持自助退，请走工单退款 11: 涉及推广奖励渠道订单，请提工单咨询 12: 根据业务侧产品规定，该资源不允许退款
    pub return_fail_code: Option<i64>,
    /// 实例退还失败错误信息。
    pub return_fail_message: Option<String>,
}

/// 实例流量包详情
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceTrafficPackage {
    /// 实例ID。
    pub instance_id: Option<String>,
    /// 流量包详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub traffic_package_set: Vec<TrafficPackage>,
}

/// 实例违规详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceViolationDetail {
    /// 来源：RESTRICT：封禁、FREEZW：冻结
    pub source: Option<String>,
    /// 是否允许自助解封：1是，2否
    pub state: Option<String>,
    /// 违规类型
    pub reason: Option<String>,
    /// 违规内容（URL、关联域名）
    pub content: Option<String>,
}

/// 描述了启动配置创建实例的公网可访问性，声明了实例的公网使用计费模式，最大带宽等。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InternetAccessible {
    /// 网络计费类型，取值范围： 按流量包付费：TRAFFIC_POSTPAID_BY_HOUR 按带宽付费： BANDWIDTH_POSTPAID_BY_HOUR
    pub internet_charge_type: Option<String>,
    /// 公网出带宽上限，单位：Mbps。
    pub internet_max_bandwidth_out: Option<i64>,
    /// 是否分配公网 IP。
    pub public_ip_assigned: Option<bool>,
}

/// `IsolateInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/73214>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct IsolateInstancesRequest {
    /// 实例ID列表。一个或多个待操作的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。每次请求退还实例和数据盘数量总计上限为20。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 是否退还挂载的数据盘。取值范围： TRUE：表示退还实例同时退还其挂载的数据盘。 FALSE：表示退还实例同时不再退还其挂载的数据盘。 默认取值：TRUE。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub isolate_data_disk: Option<bool>,
}

/// 实例密码登录配置信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LoginConfiguration {
    /// "YES"代表选择自动生成密码，这时不指定Password字段。 "NO"代表选择自定义密码，这时要指定Password字段。
    #[builder(into)]
    pub auto_generate_password: Option<String>,
    /// 实例登录密码。具体按照操作系统的复杂度要求。 `LINUX_UNIX` 实例密码必须 8-30 位，推荐使用 12
    /// 位以上密码，不能包含空格，不能以“/”开头，至少包含以下字符中的三种不同字符，字符种类： 小写字母：\[a-z\] 大写字母：\[A-Z\] 数字：0-9 特殊字符：
    /// ()\`\~!@#$%^&\*-+=\_|{}\[\]:;' <\>,.?/ `WINDOWS` 实例密码必须 12-30
    /// 位，不能包含空格，不能以“/”开头且不包括用户名，至少包含以下字符中的三种不同字符： 小写字母：\[a-z\] 大写字母：\[A-Z\] 数字：0-9
    /// 特殊字符：()\`~!@#$%^&\*-+=\_|{}\[\]:;' <\>,.?/
    #[builder(into)]
    pub password: Option<String>,
    /// 密钥ID列表，最多同时指定5个密钥。关联密钥后，就可以通过对应的私钥来访问实例。密钥与密码不能同时指定，同时WINDOWS操作系统不支持指定密钥。密钥ID列表可以通过[DescribeKeyPairs](https://cloud.tencent.com/document/product/1207/55540)接口获取。
    #[builder(into)]
    pub key_ids: Option<Vec<String>>,
}

/// 描述了实例登录相关配置与信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LoginSettings {
    /// 密钥 ID 列表。关联密钥后，就可以通过对应的私钥来访问实例。注意：此字段可能返回 \[\]，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub key_ids: Vec<String>,
}

/// 描述了实例可变更的套餐。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyBundle {
    /// 更改实例套餐后需要补的差价。
    pub modify_price: Option<Price>,
    /// 变更套餐状态。取值： SOLD_OUT：套餐售罄 AVAILABLE：支持套餐变更 UNAVAILABLE：暂不支持套餐变更
    pub modify_bundle_state: Option<String>,
    /// 套餐信息。
    pub bundle: Option<Bundle>,
    /// 不支持套餐变更原因信息。变更套餐状态为"AVAILABLE"时, 该信息为空
    pub not_support_modify_message: Option<String>,
}

/// `ModifyInstancesAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55548>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesAttributeRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 实例名称。可任意命名，但不得超过 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
}

/// `ModifyInstancesBundleRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/82998>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesBundleRequest {
    /// 实例ID列表。一个或多个待操作的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。每次请求批量实例的上限为15。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 待变更的套餐Id。注意不可和当前要升配的实例套餐ID相同。可通过[DescribeBundles](https://cloud.tencent.com/document/api/1207/47575)接口返回值中的BundleId获取。
    #[builder(into)]
    pub bundle_id: String,
    /// 是否自动抵扣代金券。取值范围： true：表示自动抵扣代金券 false：表示不自动抵扣代金券 默认取值：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_voucher: Option<bool>,
}

/// `ModifyInstancesRenewFlagRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55547>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesRenewFlagRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 自动续费标识。取值范围： – NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 – NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费 –
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不通知过期不自动续费
    /// 若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，实例到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: String,
}

/// `RebootInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47572>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RebootInstancesRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 关机类型。 取值范围： – SOFT：表示软关机 – HARD：表示硬关机 – SOFT_FIRST：表示优先软关机，失败再执行硬关机 默认取值：SOFT_FIRST。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stop_type: Option<String>,
}

/// `RenewInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/73099>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RenewInstancesRequest {
    /// 实例ID列表。一个或多个待操作的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。若指定实例的付费模式为预付费则该参数必传。
    #[builder(into)]
    pub instance_charge_prepaid: InstanceChargePrepaid,
    /// 是否续费弹性数据盘。取值范围： TRUE：表示续费实例同时续费其挂载的数据盘 FALSE：表示续费实例同时不再续费其挂载的数据盘 默认取值：TRUE。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_data_disk: Option<bool>,
    /// 是否自动抵扣代金券。取值范围： TRUE：表示自动抵扣代金券 FALSE：表示不自动抵扣代金券 默认取值：FALSE。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_voucher: Option<bool>,
}

/// 描述了镜像重置信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResetInstanceBlueprint {
    /// 镜像详细信息
    pub blueprint_info: Option<Blueprint>,
    /// 实例镜像是否可重置为目标镜像。 取值： true（允许） false（不允许）
    pub is_resettable: Option<bool>,
    /// 不可重置信息.当镜像可重置时为""
    pub non_resettable_message: Option<String>,
}

/// `ResetInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47571>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetInstanceRequest {
    /// 实例 ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_id: String,
    /// 镜像 ID。可通过[DescribeBlueprints](https://cloud.tencent.com/document/product/1207/47689)接口返回值中的BlueprintId获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub blueprint_id: Option<String>,
    /// 要创建的容器配置列表。 注意：仅重装的镜像类型为Docker时支持传入该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub containers: Option<Vec<DockerContainerConfiguration>>,
    /// 实例登录信息配置。默认缺失情况下代表用户选择实例创建后设置登录密码或绑定密钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_configuration: Option<LoginConfiguration>,
}

/// `ResetInstancesPasswordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55546>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetInstancesPasswordRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过 DescribeInstances 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 实例登录密码。不同操作系统类型密码复杂度限制不一样，具体如下： LINUX_UNIX 实例密码必须 8-30 位，推荐使用 12
    /// 位以上密码，不能以“/”开头，至少包含以下字符中的三种不同字符，字符种类： 小写字母：\[a-z\] 大写字母：\[A-Z\] 数字：0-9 特殊字符：
    /// ()\`~!@#$%^&*-+=_|{}\[\]:;' <\>,.?/ WINDOWS 实例密码必须 12-30 位，不能以“/”开头且不包括用户名，至少包含以下字符中的三种不同字符
    /// 小写字母：\[a-z\] 大写字母：\[A-Z\] 数字： 0-9 特殊字符：()\`~!@#$%^&*-+=_|{}\[\]:;' <\>,.?/ 如果实例即包含 LINUX_UNIX
    /// 实例又包含 WINDOWS 实例，则密码复杂度限制按照 WINDOWS 实例的限制。
    #[builder(into)]
    pub password: String,
    /// 待重置密码的实例操作系统用户名。不得超过 64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub username: Option<String>,
}

/// `StartInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47570>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StartInstancesRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `StopInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/47569>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StopInstancesRequest {
    /// 实例 ID 列表。每次请求批量实例的上限为 100。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 关机类型。取值范围： SOFT：表示软关机 HARD：表示硬关机 SOFT_FIRST：表示优先软关机，失败再执行硬关机 默认取值：SOFT_FIRST
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stop_type: Option<String>,
}

/// 实例支持IPv6详情描述。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SupportIpv6Detail {
    /// 是否支持开启IPv6。
    pub is_support: Option<bool>,
    /// 详情。 当IsSupport为True，Detail枚举值为: EFFECTIVE_IMMEDIATELY: 立即生效 EFFECTIVE_AFTER_REBOOT:
    /// 分配过程需要开关机，用户需备份数据 当IsSupport为False，Detail枚举值为: HAD_BEEN_ASSIGNED: 已分配IPv6地址 REGION_NOT_SUPPORT:
    /// 地域不支持 BLUEPRINT_NOT_SUPPORT: 镜像不支持 BUNDLE_INSTANCE_NOT_SUPPORT: 套餐实例不支持
    /// BUNDLE_BANDWIDTH_NOT_SUPPORT: 套餐带宽不支持
    pub detail: Option<String>,
    /// 提示信息。
    pub message: Option<String>,
}

/// 描述了操作系统所在块设备即系统盘的信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SystemDisk {
    /// 系统盘类型。 取值范围： LOCAL_BASIC：本地硬盘 LOCAL_SSD：本地 SSD 硬盘 CLOUD_BASIC：普通云硬盘 CLOUD_SSD：SSD 云硬盘
    /// CLOUD_PREMIUM：高性能云硬盘
    pub disk_type: Option<String>,
    /// 系统盘大小，单位：GB。
    pub disk_size: Option<i64>,
    /// 系统盘ID。
    pub disk_id: Option<String>,
}

/// `TerminateInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55545>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TerminateInstancesRequest {
    /// 实例ID列表。可通过[DescribeInstances](https://cloud.tencent.com/document/api/1207/47573)接口返回值中的InstanceId获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// 流量包详情
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TrafficPackage {
    /// 流量包ID。
    pub traffic_package_id: Option<String>,
    /// 流量包生效周期内已使用流量，单位字节。
    pub traffic_used: Option<i64>,
    /// 流量包生效周期内的总流量，单位字节。
    pub traffic_package_total: Option<i64>,
    /// 流量包生效周期内的剩余流量，单位字节。
    pub traffic_package_remaining: Option<i64>,
    /// 流量包生效周期内超出流量包额度的流量，单位字节。
    pub traffic_overflow: Option<i64>,
    /// 流量包生效周期开始时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub start_time: Option<String>,
    /// 流量包生效周期结束时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub end_time: Option<String>,
    /// 流量包到期时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub deadline: Option<String>,
    /// 流量包状态： NETWORK_NORMAL：正常 OVERDUE_NETWORK_DISABLED：欠费断网
    pub status: Option<String>,
}
