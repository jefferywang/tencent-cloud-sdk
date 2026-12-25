//! 资源预留券相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

#[allow(unused_imports)]
use super::common::*;

/// `CreateReservedInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99167>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateReservedInstancesRequest {
    /// 预留券实例规格。
    #[builder(into)]
    pub reserved_instance_spec: ReservedInstanceSpec,
    /// 购买实例数量，一次最大购买数量为300。
    #[builder(into)]
    pub instance_count: u64,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。
    #[builder(into)]
    pub instance_charge_prepaid: InstanceChargePrepaid,
    /// 预留券名称，名称不得超过60个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 用于保证请求幂等性的字符串。该字符串由客户生成，需保证不同请求之间唯一，最大值不超过64个ASCII字符。若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 是否只预检此次请求。 true：只预检，不会创建实例。默认值为：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
}

/// `CreateReservedInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99167>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateReservedInstancesResponse {
    /// 预留券实例 ID。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub reserved_instance_ids: Vec<String>,
}

/// `DeleteReservedInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99166>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteReservedInstancesRequest {
    /// 预留券实例ID。可通过 [DescribeReservedInstances](https://cloud.tencent.com/document/product/457/99162) 接口返回值中的ReservedInstanceId获取。
    #[builder(into)]
    pub reserved_instance_ids: Vec<String>,
}

/// `DescribePodDeductionRateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99165>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePodDeductionRateRequest {
    /// 可用区
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 集群 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 节点 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_name: Option<String>,
}

/// `DescribePodDeductionRateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99165>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePodDeductionRateResponse {
    /// 各个规格的 可被预留券抵扣的Pod 抵扣率
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pod_deduction_rate_set: Vec<PodDeductionRate>,
}

/// `DescribePodsBySpecRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99164>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePodsBySpecRequest {
    /// 核数
    #[builder(into)]
    pub cpu: f64,
    /// 内存，单位：GiB
    #[builder(into)]
    pub memory: f64,
    /// 卡数，有0.25、0.5、1、2、4和8
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub gpu_num: Option<String>,
    /// 可用区
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 集群 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 节点 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_name: Option<String>,
    /// 偏移量，默认0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// pod-type 按照**【Pod 类型**】进行过滤。资源类型：intel、amd、v100、t4、a10\*gnv4、a10\*gnv4v等。 类型：String 必选：否
    /// pod-deduct 按照**【上个周期抵扣的Pod**】进行过滤。Values可不设置。 必选：否 pod-not-deduct
    /// 按照**【上个周期未抵扣的Pod**】进行过滤。Values可不设置。 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribePodsBySpecResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99164>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePodsBySpecResponse {
    /// Pod 总数
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// Pod 节点信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pod_set: Vec<PodNodeInfo>,
}

/// `DescribeRIUtilizationDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99163>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRIUtilizationDetailRequest {
    /// 偏移量，默认0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// reserved-instance-id 按照**【预留实例ID**】进行过滤。预留实例ID形如：eksri-xxxxxxxx。 类型：String 必选：否 begin-time
    /// 按照**【抵扣开始时间**】进行过滤。形如：2023-06-28 15:27:40。 类型：String 必选：否 end-time
    /// 按照**【抵扣结束时间**】进行过滤。形如：2023-06-28 15:27:40。 类型：String 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeRIUtilizationDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99163>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRIUtilizationDetailResponse {
    /// 总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ri_utilization_detail_set: Vec<RIUtilizationDetail>,
}

/// `DescribeReservedInstanceUtilizationRateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/109337>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeReservedInstanceUtilizationRateRequest {
    /// 可用区
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 集群 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 节点 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_name: Option<String>,
}

/// `DescribeReservedInstanceUtilizationRateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/109337>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeReservedInstanceUtilizationRateResponse {
    /// 预留券使用率
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub utilization_rate_set: Vec<ReservedInstanceUtilizationRate>,
    /// 按量计费的 Pod 总数
    pub pod_num: Option<u64>,
    /// Pod 被预留券抵扣的抵扣率
    pub pod_rate: Option<f64>,
}

/// `DescribeReservedInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99162>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeReservedInstancesRequest {
    /// 偏移量，默认0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// status 按照**【状态**】进行过滤。状态：Creating：创建中、Active：生效中、Expired：已过期、Refunded：已退还。 类型：String 必选：否
    /// resource-type 按照**【资源类型**】进行过滤。资源类型：common、amd、v100、t4、a10\*gnv4、a10\*gnv4v等，common表示通用类型。
    /// 类型：String 必选：否 cpu 按照**【核数**】进行过滤。 类型：String 必选：否 memory 按照**【内存**】进行过滤。 类型：String 必选：否 gpu
    /// 按照**【GPU卡数**】进行过滤，取值有0.25、0.5、1、2、4等。 类型：String 必选：否 cluster-id 按照**【集群ID**】进行过滤。 类型：String 必选：否
    /// node-name 按照**【节点名称**】进行过滤。 类型：String 必选：否 scope
    /// 按照**【可用区**】进行过滤。比如：ap-guangzhou-2，为空字符串表示地域抵扣范围。如果只过滤可用区抵扣范围，需要同时将cluster-id、node-name设置为空字符串。
    /// 类型：String 必选：否 reserved-instance-id 按照**【预留实例ID**】进行过滤。预留实例ID形如：eksri-xxxxxxxx。 类型：String 必选：否
    /// reserved-instance-name 按照**【预留实例名称**】进行过滤。 类型：String 必选：否 reserved-instance-deduct
    /// 按照**【上个周期抵扣的预留券**】进行过滤。Values可不设置。 必选：否 reserved-instance-not-deduct
    /// 按照**【上个周期未抵扣的预留券**】进行过滤。Values可不设置。 必选：否
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 排序字段。支持CreatedAt、ActiveAt、ExpireAt。默认值CreatedAt。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_field: Option<String>,
    /// 排序方法。顺序：ASC，倒序：DESC。默认值DESC。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_direction: Option<String>,
}

/// `DescribeReservedInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99162>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeReservedInstancesResponse {
    /// 总数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 预留实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub reserved_instance_set: Vec<ReservedInstance>,
}

/// 包年包月配置
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceChargePrepaid {
    /// 购买实例的时长，单位：月。取值范围：1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 24, 36。
    #[builder(into)]
    pub period: Option<u64>,
    /// 自动续费标识。取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不通知过期不自动续费
    /// 默认取值：NOTIFY_AND_MANUAL_RENEW。若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，实例到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: Option<String>,
}

/// `ModifyReservedInstanceScopeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99161>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyReservedInstanceScopeRequest {
    /// 预留券实例ID。可通过 [DescribeReservedInstances](https://cloud.tencent.com/document/product/457/99162) 接口返回值中的ReservedInstanceId获取。
    #[builder(into)]
    pub reserved_instance_ids: Vec<String>,
    /// 预留券抵扣范围信息
    #[builder(into)]
    pub reserved_instance_scope: ReservedInstanceScope,
}

/// 可被预留券抵扣的 Pod 某种规格的抵扣率
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PodDeductionRate {
    /// Pod的 CPU
    pub cpu: Option<f64>,
    /// Pod 的内存，单位：GiB
    pub memory: Option<f64>,
    /// Pod 的类型，
    /// intel，amd，windows-common，windows-amd，sa4，sa5，s7，s8，t4，v100，l20，l40，a10\*gnv4，a10\*gnv4v，a10\*pnv4
    pub r#type: Option<String>,
    /// Pod 的 GPU 卡数，Pod 类型为 GPU 时有效。
    pub gpu_num: Option<String>,
    /// 这种规格的 Pod总数
    pub total_num: Option<u64>,
    /// 这种规格的 Pod被预留券抵扣的数量
    pub deduction_num: Option<u64>,
}

/// Pod所在的节点信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PodNodeInfo {
    /// 集群 ID
    pub cluster_id: Option<String>,
    /// 节点 ID
    pub node_name: Option<String>,
    /// 可用区
    pub zone: Option<String>,
    /// 命名空间
    pub namespace: Option<String>,
    /// Pod 名称
    pub name: Option<String>,
}

/// 预留券抵扣详情
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RIUtilizationDetail {
    /// 预留券ID
    pub reserved_instance_id: Option<String>,
    /// Pod唯一ID
    pub eks_id: Option<String>,
    /// 集群ID
    pub cluster_id: Option<String>,
    /// Pod的名称
    pub name: Option<String>,
    /// Pod的命名空间
    pub namespace: Option<String>,
    /// 工作负载类型，如 deployment、statefulset和pod等。
    pub kind: Option<String>,
    /// 工作负载名称
    pub kind_name: Option<String>,
    /// Pod的uid
    pub uid: Option<String>,
    /// 用量开始时间
    pub start_time: Option<String>,
    /// 用量结束时间
    pub end_time: Option<String>,
    /// 抵扣资源所属产品
    pub product: Option<String>,
}

/// `RenewReservedInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/99158>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RenewReservedInstancesRequest {
    /// 预留券实例ID。可通过 [DescribeReservedInstances](https://cloud.tencent.com/document/product/457/99162) 接口返回值中的ReservedInstanceId获取，每次请求实例的上限为100。
    #[builder(into)]
    pub reserved_instance_ids: Vec<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的续费时长、是否设置自动续费等属性。
    #[builder(into)]
    pub instance_charge_prepaid: InstanceChargePrepaid,
    /// 用于保证请求幂等性的字符串。该字符串由客户生成，需保证不同请求之间唯一，最大值不超过64个ASCII字符。若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
}

/// 预留实例
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReservedInstance {
    /// 预留实例ID
    pub reserved_instance_id: Option<String>,
    /// 预留实例名称
    pub reserved_instance_name: Option<String>,
    /// 预留券状态
    pub status: Option<String>,
    /// 有效期，单位：月
    pub time_span: Option<u64>,
    /// 抵扣资源类型
    pub resource_type: Option<String>,
    /// 资源核数
    pub cpu: Option<f64>,
    /// 资源内存，单位：Gi
    pub memory: Option<f64>,
    /// 预留券的范围，默认值region。
    pub scope: Option<String>,
    /// 创建时间
    pub created_at: Option<String>,
    /// 生效时间
    pub active_at: Option<String>,
    /// 过期时间
    pub expire_at: Option<String>,
    /// GPU卡数
    pub gpu_count: Option<String>,
    /// 自动续费标记
    pub auto_renew_flag: Option<i64>,
    /// 集群 ID
    pub cluster_id: Option<String>,
    /// 节点名称
    pub node_name: Option<String>,
    /// 上个周期预留券的抵扣状态，Deduct：已抵扣、NotDeduct：未抵扣
    pub deduct_status: Option<String>,
}

/// 预留券抵扣范围的描述信息，当抵扣范围为 Region 时，表示地域抵扣，其他参数不需要传；当抵扣范围为 Zone 时，表示可用区抵扣，Zone 参数必传；当抵扣范围为 Node
/// 时，表示节点抵扣，参数 Zone、ClusterId和NodeName均必传。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReservedInstanceScope {
    /// 抵扣范围，取值：Region、Zone 和 Node
    #[builder(into)]
    pub scope: Option<String>,
    /// 可用区
    #[builder(into)]
    pub zone: Option<String>,
    /// 集群 ID
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 节点 ID
    #[builder(into)]
    pub node_name: Option<String>,
}

/// 预留券规格
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReservedInstanceSpec {
    /// 资源类型：common、amd、v100、t4、a10\*gnv4、a10\*gnv4v、a10\*pnv4、windows-common、windows-amd，common表示通用类型。
    pub r#type: Option<String>,
    /// 核数
    #[builder(into)]
    pub cpu: Option<f64>,
    /// 内存，单位：GiB
    #[builder(into)]
    pub memory: Option<f64>,
    /// GPU卡数，当Type为GPU类型时设置。
    #[builder(into)]
    pub gpu: Option<f64>,
}

/// 预留券的使用率信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReservedInstanceUtilizationRate {
    /// 使用率
    pub rate: Option<f64>,
    /// 预留券数量
    pub num: Option<u64>,
    /// 核数
    pub cpu: Option<f64>,
    /// 内存，单位：GiB
    pub memory: Option<f64>,
    /// 预留券类型, common：CPU通用，amd：AMD专用，windows-common: Windows容器 CPU通用，windows-amd：Windows容器
    /// AMD专用，sa4，sa5，s7，s8，t4，v100，l20，l40，a10\*gnv4，a10\*gnv4v，a10\*pnv4
    pub r#type: Option<String>,
    /// GPU 卡数
    pub gpu_num: Option<String>,
    /// 可用区
    pub zone: Option<String>,
    /// 集群 ID
    pub cluster_id: Option<String>,
    /// 节点 ID
    pub node_name: Option<String>,
    /// Pod 数量
    pub pod_num: Option<u64>,
}
