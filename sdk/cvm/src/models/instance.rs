//! 实例相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

#[allow(unused_imports)]
use super::common::*;

/// 配额详情
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccountQuota {
    /// 后付费配额列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub post_paid_quota_set: Vec<PostPaidQuota>,
    /// 预付费配额列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pre_paid_quota_set: Vec<PrePaidQuota>,
    /// spot配额列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub spot_paid_quota_set: Vec<SpotPaidQuota>,
    /// 镜像配额列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub image_quota_set: Vec<ImageQuota>,
    /// 置放群组配额列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disaster_recover_group_quota_set: Vec<DisasterRecoverGroupQuota>,
}

/// 配额详情概览
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccountQuotaOverview {
    /// 地域
    pub region: Option<String>,
    /// 配额数据
    pub account_quota: Option<AccountQuota>,
}

/// 属性信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Attribute {
    /// 实例的自定义数据。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub user_data: Option<SecretString>,
}

impl Attribute {
    /// 暴露实例自定义数据明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn user_data(&self) -> Option<&str> {
        expose_option_secret(&self.user_data)
    }
}

/// 描述了实例CPU拓扑结构的相关信息。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CpuTopology {
    /// 决定启用的CPU物理核心数。
    #[builder(into)]
    pub core_count: Option<i64>,
    /// 每核心线程数。该参数决定是否开启或关闭超线程。 1 表示关闭超线程 2 表示开启超线程 不设置时，实例使用默认的超线程策略。开关超线程请参考文档：[开启与关闭超线程](https://cloud.tencent.com/document/product/213/103798)。
    #[builder(into)]
    pub thread_per_core: Option<i64>,
}

/// `DeleteInstancesActionTimerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/103951>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteInstancesActionTimerRequest {
    /// 定时任务ID列表，可以通过[ DescribeInstancesActionTimer ](https://cloud.tencent.com/document/product/213/103950)接口查询。只能删除未执行的定时任务。
    #[builder(into)]
    pub action_timer_ids: Vec<String>,
}

/// `DescribeAccountQuotaRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/55628>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAccountQuotaRequest {
    /// zone 按照【 可用区 】进行过滤。可用区形如：ap-guangzhou-6。 类型：String 必选：否 可选项： 可用区列表 quota-type 按照【 配额类型
    /// 】进行过滤。配额类型形如：PostPaidQuotaSet。 类型：String 必选：否 可选项： PostPaidQuotaSet: 后付费配额 PrePaidQuotaSet:
    /// 预付费配额 SpotPaidQuotaSet: 竞价配额 ImageQuotaSet: 镜像配额 DisasterRecoverGroupQuotaSet: 置放群组配额
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeAccountQuotaResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/55628>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAccountQuotaResponse {
    /// 用户appid
    pub app_id: Option<u64>,
    /// 配额数据
    pub account_quota_overview: Option<AccountQuotaOverview>,
}

/// `DescribeInstanceFamilyConfigsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15748>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceFamilyConfigsRequest {}

/// `DescribeInstanceFamilyConfigsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15748>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceFamilyConfigsResponse {
    /// 实例机型组配置的列表信息
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_family_config_set: Vec<InstanceFamilyConfig>,
}

/// `DescribeInstanceTypeConfigsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15749>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceTypeConfigsRequest {
    /// zone 按照【 可用区 】进行过滤。可用区形如：ap-guangzhou-6。 类型：String 必选：否 可选项： 可用区列表 instance-family 按照【 实例机型系列
    /// 】进行过滤。实例机型系列形如：S1、I1、M1等。具体取值参见[实例类型](https://cloud.tencent.com/document/product/213/11518)描述。 类型：String 必选：否 instance-type 按照【 实例类型
    /// 】进行过滤。实例类型形如：S5.12XLARGE128、S5.12XLARGE96等。具体取值参见[实例规格](https://cloud.tencent.com/document/product/213/11518)描述。 类型：String 必选：否
    /// 每次请求的`Filters`的上限为10，`Filter.Values`的上限为1。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeInstanceTypeConfigsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15749>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceTypeConfigsResponse {
    /// 实例机型配置列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_type_config_set: Vec<InstanceTypeConfig>,
}

/// `DescribeInstanceVncUrlRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/18150>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceVncUrlRequest {
    /// 一个操作的实例ID。可通过[ DescribeInstances ](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeInstanceVncUrlResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/18150>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceVncUrlResponse {
    /// 实例的管理终端地址。
    pub instance_vnc_url: Option<String>,
}

/// `DescribeInstancesActionTimerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/103950>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesActionTimerRequest {
    /// 定时任务ID列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub action_timer_ids: Option<Vec<String>>,
    /// 按照一个或者多个实例ID查询。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 定时器动作，目前仅支持销毁一个值：TerminateInstances。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub timer_action: Option<String>,
    /// 定时任务执行时间的结束范围，用于条件筛选，格式如2018-05-01 19:00:00。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_action_time: Option<String>,
    /// 定时任务执行时间的开始范围，用于条件筛选，格式如2018-05-01 19:00:00。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_action_time: Option<String>,
    /// 定时任务状态列表。 UNDO：未执行 DOING：正在执行 DONE：执行完成。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status_list: Option<Vec<String>>,
}

/// `DescribeInstancesActionTimerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/103950>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesActionTimerResponse {
    /// 定时任务信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub action_timers: Vec<ActionTimer>,
}

/// `DescribeInstancesAttributesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/116941>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesAttributesRequest {
    /// 需要获取的实例属性。可选值： UserData: 实例自定义数据
    #[builder(into)]
    pub attributes: Vec<String>,
    /// 实例ID列表。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `DescribeInstancesAttributesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/116941>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesAttributesResponse {
    /// 指定的实例属性列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_set: Vec<InstanceAttribute>,
}

/// `DescribeInstancesModificationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/60294>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesModificationRequest {
    /// 一个或多个待查询的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。每次请求批量实例的上限为20。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// status 按照【 配置规格状态 】进行过滤。配置规格状态形如：SELL(表示实例可售卖)、UNAVAILABLE(表示实例不可用)。 类型：String 必选：否
    /// 每次请求的`Filters`的上限为10，`Filter.Values`的上限为2。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeInstancesModificationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/60294>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesModificationResponse {
    /// 实例调整的机型配置的数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 实例支持调整的机型配置列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_type_config_status_set: Vec<InstanceTypeConfigStatus>,
}

/// `DescribeInstancesOperationLimitRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/34316>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesOperationLimitRequest {
    /// 按照一个或者多个实例ID查询，可通过[DescribeInstances](https://cloud.tencent.com/document/api/213/15728)API返回值中的InstanceId获取。实例ID形如：ins-xxxxxxxx。（此参数的具体格式可参考API[简介](https://cloud.tencent.com/document/api/213/15688)的ids.N一节）。每次请求的实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 实例操作。 INSTANCE_DEGRADE：实例降配操作 INTERNET_CHARGE_TYPE_CHANGE：实例调整带宽付费模式操作
    #[builder(into)]
    pub operation: String,
}

/// `DescribeInstancesOperationLimitResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/34316>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesOperationLimitResponse {
    /// 该参数表示调整配置操作（降配）限制次数查询。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_operation_limit_set: Vec<OperationCountLimit>,
}

/// `DescribeInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15728>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesRequest {
    /// 按照一个或者多个实例ID查询。实例ID例如：`ins-xxxxxxxx`。（此参数的具体格式可参考API[简介](https://cloud.tencent.com/document/api/213/15688)的`ids.N`一节）。每次请求的实例的上限为100。参数不支持同时指定`InstanceIds`和`Filters`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// zone 按照【 可用区 】进行过滤。可用区例如：ap-guangzhou-6。 类型：String 必选：否 可选项： 可用区列表 project-id 按照【 项目ID
    /// 】进行过滤，可通过调用[DescribeProjects](https://cloud.tencent.com/document/api/651/78725)查询已创建的项目列表或登录[控制台](https://console.cloud.tencent.com/cvm/index)进行查看；也可以调用[AddProject](https://cloud.tencent.com/document/api/651/81952)创建新的项目。项目ID例如：1002189。 类型：Integer 必选：否 host-id 按照【
    /// [CDH](https://cloud.tencent.com/document/product/416) ID 】进行过滤。[CDH](https://cloud.tencent.com/document/product/416) ID例如：host-xxxxxxxx。 类型：String 必选：否 dedicated-cluster-id 按照【 [CDC](https://cloud.tencent.com/document/product/1346) ID 】进行过滤。[CDC](https://cloud.tencent.com/document/product/1346)
    /// ID例如：cluster-xxxxxxx。 类型：String 必选：否 vpc-id 按照【 VPC ID 】进行过滤。VPC ID例如：vpc-xxxxxxxx。 类型：String
    /// 必选：否 subnet-id 按照【 子网ID 】进行过滤。子网ID例如：subnet-xxxxxxxx。 类型：String 必选：否 instance-id 按照【 实例ID
    /// 】进行过滤。实例ID例如：ins-xxxxxxxx。 类型：String 必选：否 uuid 按照【 实例UUID
    /// 】进行过滤。实例UUID例如：xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx。 类型：String 必选：否 security-group-id 按照【 安全组ID
    /// 】进行过滤。安全组ID例如: sg-8jlk3f3r。 类型：String 必选：否 instance-name 按照【 实例名称 】进行过滤。 类型：String 必选：否
    /// instance-charge-type 按照【 实例计费模式 】进行过滤。(PREPAID：表示预付费，即包年包月 | POSTPAID_BY_HOUR：表示后付费，即按量计费 |
    /// CDHPAID：表示[CDH](https://cloud.tencent.com/document/product/416)付费，即只对[CDH](https://cloud.tencent.com/document/product/416)计费，不对[CDH](https://cloud.tencent.com/document/product/416)上的实例计费。) 类型：String 必选：否 instance-state 按照【 实例状态 】进行过滤。状态类型详见[实例状态表](https://cloud.tencent.com/document/api/213/15753#InstanceStatus)
    /// 类型：String 必选：否 private-ip-address 按照【 实例主网卡的内网IP 】进行过滤。 类型：String 必选：否 public-ip-address 按照【
    /// 实例主网卡的公网IP 】进行过滤，包含实例创建时自动分配的IP和实例创建后手动绑定的弹性IP。 类型：String 必选：否 ipv6-address 按照【 实例的IPv6地址 】进行过滤。
    /// 类型：String 必选：否 tag-key 按照【 标签键 】进行过滤。 类型：String 必选：否 tag-value 按照【 标签值 】进行过滤。 类型：String 必选：否
    /// tag:tag-key 按照【 标签键值对 】进行过滤。tag-key使用具体的标签键进行替换。使用请参考示例2。 类型：String 必选：否 creation-start-time 按照【
    /// 创建实例请求的起始时间 】进行过滤。例如：2023-06-01 00:00:00。 类型：String 必选：否 creation-end-time 按照【 创建实例请求的截止时间
    /// 】进行过滤。例如：2023-06-01 00:00:00。 类型：String 必选：否
    /// 每次请求的`Filters`的上限为10，`Filter.Values`的上限为5。参数不支持同时指定`InstanceIds`和`Filters`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15728>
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

/// `DescribeInstancesStatusRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15738>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstancesStatusRequest {
    /// 按照一个或者多个实例ID查询。实例ID形如：`ins-dyzp06q6`。此参数的具体格式可参考API[简介](https://cloud.tencent.com/document/api/213/15688)的`ids.N`一节）。每次请求的实例的上限为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 偏移量，默认为0。关于`Offset`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为20，最大值为100。关于`Limit`的更进一步介绍请参考 API [简介](https://cloud.tencent.com/document/api/213/15688)中的相关小节。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeInstancesStatusResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15738>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstancesStatusResponse {
    /// 符合条件的实例状态数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// [实例状态](https://cloud.tencent.com/document/api/213/15753#InstanceStatus) 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_status_set: Vec<InstanceStatus>,
}

/// `DescribeResourcePoolPackInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129954>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourcePoolPackInstancesRequest {
    /// 实例资源池ID列表。形如：rpp-39kj2fsb。每次请求的实例的上限为100。
    #[builder(into)]
    pub dedicated_resource_pack_ids: Vec<String>,
}

/// `DescribeResourcePoolPackInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129954>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourcePoolPackInstancesResponse {
    /// 实例资源池内已创建的实例详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dedicated_resource_pack_instance_set: Vec<ResourcePoolPackInstance>,
}

/// `DescribeResourcePoolPackTypeConfigsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129953>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourcePoolPackTypeConfigsRequest {
    /// zone 按照【 可用区 】进行过滤。形如：ap-guangzhou-6。 类型：String 必选：是 可选项： 可用区列表 instance-family 按照【 实例族
    /// 】进行过滤。形如：SA9。 类型：String 必选：否 instance-type 按照【 实例规格 】进行过滤。形如：SA9.96XLARGE1152。 类型：String 必选：否
    /// 每次请求的`Filters`的上限为10。
    #[builder(into)]
    pub filters: Vec<Filter>,
}

/// `DescribeResourcePoolPackTypeConfigsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129953>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourcePoolPackTypeConfigsResponse {
    /// 支持实例资源池的机型规格列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_type_config_set: Vec<InstanceTypeConfig>,
}

/// `DescribeResourcePoolPacksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129952>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourcePoolPacksRequest {
    /// 返回数量，默认值为10，最小值为10，最大值为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_results: Option<i64>,
    /// 分页标记，用于获取下一页数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub next_token: Option<String>,
    /// dedicated-resource-pack-id 按照【 实例资源池ID 】进行过滤。形如：rpp-rn99mzt2。 类型：String 必选：否 zone 按照【 可用区
    /// 】进行过滤。形如：ap-guangzhou-6。 类型：String 必选：否 可选项： 可用区列表 instance-family 按照【 实例类型 】进行过滤。形如：SA9。
    /// 类型：String 必选：否 instance-type 按照【 实例规格 】进行过滤。形如：SA9.96XLARGE1152。 类型：String 必选：否 status 按照【
    /// 实例资源池状态 】进行过滤。 类型：String 必选：否 可选项：CREATING (创建中) | ACTIVE (运行中) | RETIRED (已过期)
    /// 每次请求的`Filters`的上限为10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeResourcePoolPacksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129952>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourcePoolPacksResponse {
    /// 符合条件的实例资源池列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dedicated_resource_pack_set: Vec<ResourcePoolPack>,
    /// 下一页数据的标记，用于分页查询。值为空时表示已到最后一页。
    pub next_token: Option<String>,
}

/// `DescribeZoneInstanceConfigInfosRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17378>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeZoneInstanceConfigInfosRequest {
    /// zone 按照【 可用区 】进行过滤。可用区形如：ap-guangzhou-6。 类型：String 必选：否 可选项： 可用区列表 instance-family 按照【 实例机型系列
    /// 】进行过滤。实例机型系列形如：S1、I1、M1等。具体取值参见[实例类型](https://cloud.tencent.com/document/product/213/11518)描述。 类型：String 必选：否 instance-type 按照【 实例机型
    /// 】进行过滤。不同实例机型指定了不同的资源规格，具体取值可通过调用接口 [DescribeInstanceTypeConfigs](https://cloud.tencent.com/document/product/213/15749) 来获得最新的规格表或参见[实例类型](https://cloud.tencent.com/document/product/213/11518)描述。若不指定该参数，则默认查询筛选条件下所有机型。 类型：String 必选：否
    /// instance-charge-type 按照【 实例计费模式 】进行过滤。 – PREPAID：预付费，即包年包月 – POSTPAID_BY_HOUR：后付费，即按量计费 –
    /// CDHPAID：独享子机 – SPOTPAID：竞价付费 – CDCPAID：专用集群付费 类型：String 必选：否 sort-keys
    /// 按关键字进行排序,格式为排序字段加排序方式，中间用冒号分隔。 例如： 按cpu数逆序排序 "cpu:desc", 按mem大小顺序排序 "mem:asc" 类型：String 必选：否
    /// 每次请求的 Filters 的上限为10， Filter.Values 的上限为100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeZoneInstanceConfigInfosResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17378>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeZoneInstanceConfigInfosResponse {
    /// 可用区机型配置列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_type_quota_set: Vec<InstanceTypeQuotaItem>,
}

/// 置放群组配置数据
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DisasterRecoverGroupQuota {
    /// 可创建置放群组数量的上限。
    pub group_quota: Option<i64>,
    /// 当前用户已经创建的置放群组数量。
    pub current_num: Option<i64>,
    /// 物理机类型容灾组内实例的配额数。
    pub cvm_in_host_group_quota: Option<i64>,
    /// 交换机类型容灾组内实例的配额数。
    pub cvm_in_switch_group_quota: Option<i64>,
    /// 机架类型容灾组内实例的配额数。
    pub cvm_in_rack_group_quota: Option<i64>,
}

/// `EnterRescueModeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/109044>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnterRescueModeRequest {
    /// 需要进入救援模式的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
    /// 救援模式下系统密码。不同操作系统类型密码复杂度限制不一样，具体如下： Linux实例密码必须8到30位，至少包括两项\[a-z\]，\[A-Z\]、\[0-9\] 和 \[( ) \`
    /// ~ ! @ # $ % ^ & – = | { } \[ \] : ; ' , . ? / \]中的特殊符号。
    /// Windows实例密码必须12到30位，至少包括三项\[a-z\]，\[A-Z\]，\[0-9\] 和 \[( ) \` ~ ! @ # $ % ^ & – = | { } \[ \]
    /// : ; ' , . ? /\]中的特殊符号。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub password: SecretString,
    /// 救援模式下系统用户名
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub username: Option<String>,
    /// 实例的关闭模式。取值范围： SOFT_FIRST：表示在正常关闭失败后进行强制关闭 HARD：直接强制关闭 SOFT：仅软关机 默认取值：SOFT。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stop_type: Option<String>,
}

impl EnterRescueModeRequest {
    /// 暴露救援模式系统密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> &str {
        self.password.expose_secret()
    }
}

/// `ExitRescueModeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/109043>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ExitRescueModeRequest {
    /// 退出救援模式的实例id。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
}

/// 实例GPU信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GPUInfo {
    /// 实例GPU个数。值小于1代表VGPU类型，大于1代表GPU直通类型。
    pub gpu_count: Option<f64>,
    /// 实例GPU地址。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub gpu_id: Vec<String>,
    /// 实例GPU类型。
    pub gpu_type: Option<String>,
}

/// 镜像配额
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImageQuota {
    /// 已使用配额
    pub used_quota: Option<u64>,
    /// 总配额
    pub total_quota: Option<u64>,
}

/// `ImportInstancesActionTimerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/103949>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportInstancesActionTimerRequest {
    /// 实例id列表，可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 定时器任务信息，目前仅支持定时销毁。
    #[builder(into)]
    pub action_timer: ActionTimer,
}

/// `ImportInstancesActionTimerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/103949>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportInstancesActionTimerResponse {
    /// 定时器id列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub action_timer_ids: Vec<String>,
}

/// `InquirePricePurchaseResourcePoolPacksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129951>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquirePricePurchaseResourcePoolPacksRequest {
    /// 实例资源池预扣包所在可用区。形如：ap-guangzhou-6。可通过[DescribeZones](https://cloud.tencent.com/document/product/213/15707)接口获取可用区列表。
    #[builder(into)]
    pub zone: String,
    /// 实例资源池的规格，仅支持整机/半整机规格。形如：SA9.96XLARGE1152。
    #[builder(into)]
    pub instance_type: String,
    /// 实例资源池的数量。1个数量代表1个半整机/整机资源池。
    #[builder(into)]
    pub instance_count: i64,
    /// 实例资源池的时长，单位：月。取值范围：1-60。
    #[builder(into)]
    pub period: i64,
}

/// `InquirePricePurchaseResourcePoolPacksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129951>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquirePricePurchaseResourcePoolPacksResponse {
    /// 实例资源池价格信息。
    pub price: Option<ItemPrice>,
}

/// `InquiryPriceModifyInstancesChargeTypeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17965>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceModifyInstancesChargeTypeRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 修改后的实例[计费类型](https://cloud.tencent.com/document/product/213/2180)。 PREPAID：预付费，即包年包月。 POSTPAID_BY_HOUR：后付费，即按量付费。
    #[builder(into)]
    pub instance_charge_type: String,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。 若指定修改后实例的付费模式为预付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 是否同时切换弹性数据云盘计费模式。取值范围： true：表示切换弹性数据云盘计费模式 false：表示不切换弹性数据云盘计费模式 默认取值：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub modify_portable_data_disk: Option<bool>,
}

/// `InquiryPriceModifyInstancesChargeTypeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17965>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceModifyInstancesChargeTypeResponse {
    /// 该参数表示对应配置实例转换计费模式的价格。
    pub price: Option<Price>,
}

/// `InquiryPriceRenewInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15725>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceRenewInstancesRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的续费时长、是否设置自动续费等属性。
    #[builder(into)]
    pub instance_charge_prepaid: InstanceChargePrepaid,
    /// 试运行，测试使用，不执行具体逻辑。取值范围： true：跳过执行逻辑 false：执行逻辑 默认取值：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 是否续费弹性数据盘。取值范围： true：表示续费包年包月实例同时续费其挂载的弹性数据盘 false：表示续费包年包月实例同时不再续费其挂载的弹性数据盘 默认取值：true。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_portable_data_disk: Option<bool>,
}

/// `InquiryPriceRenewInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15725>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceRenewInstancesResponse {
    /// 该参数表示对应配置实例的价格。
    pub price: Option<Price>,
}

/// `InquiryPriceResetInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15747>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceResetInstanceRequest {
    /// 实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) API返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
    /// 指定有效的[镜像](/document/product/213/4940)ID，格式形如`img-xxx`。镜像类型分为四种： 公共镜像 自定义镜像 共享镜像 服务市场镜像 可通过以下方式获取可用的镜像ID：
    /// `公共镜像`、`自定义镜像`、`共享镜像`的镜像ID可通过登录[控制台](https://console.cloud.tencent.com/cvm/image?rid=1&imageType=PUBLIC_IMAGE)查询；`服务镜像市场`的镜像ID可通过[云市场](https://market.cloud.tencent.com/list)查询。
    /// 通过调用接口 [DescribeImages](https://cloud.tencent.com/document/api/213/15715) ，取返回信息中的`ImageId`字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_id: Option<String>,
    /// 实例系统盘配置信息。系统盘为云盘的实例可以通过该参数指定重装后的系统盘大小来实现对系统盘的扩容操作，若不指定则默认系统盘大小保持不变。系统盘大小只支持扩容不支持缩容；重装只支持修改系统盘的大小，不能修改系统盘的类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
    /// 实例登录设置。通过该参数可以设置实例的登录方式密码、密钥或保持镜像的原始登录设置。默认情况下会随机生成密码，并以站内信方式知会到用户。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认开启云监控、云安全服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 提供给实例使用的用户数据，需要以 base64 方式编码，支持的最大数据大小为 16KB。关于获取此参数的详细介绍，请参阅[Windows](https://cloud.tencent.com/document/product/213/17526)和[Linux](https://cloud.tencent.com/document/product/213/17525)启动时运行命令。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub user_data: Option<SecretString>,
}

impl InquiryPriceResetInstanceRequest {
    /// 暴露实例自定义数据明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn user_data(&self) -> Option<&str> {
        expose_option_secret(&self.user_data)
    }
}

/// `InquiryPriceResetInstanceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15747>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceResetInstanceResponse {
    /// 该参数表示重装成对应配置实例的价格。
    pub price: Option<Price>,
}

/// `InquiryPriceResetInstancesTypeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15733>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceResetInstancesTypeRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。本接口每次请求批量实例的上限为1。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 实例机型。不同实例机型指定了不同的资源规格，具体取值可参见附表[实例资源规格](https://cloud.tencent.com/document/product/213/11518)对照表，也可以调用查询[实例资源规格列表](https://cloud.tencent.com/document/product/213/15749)接口获得最新的规格表。
    #[builder(into)]
    pub instance_type: String,
}

/// `InquiryPriceResetInstancesTypeResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15733>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceResetInstancesTypeResponse {
    /// 该参数表示调整成对应机型实例的价格。
    pub price: Option<Price>,
}

/// `InquiryPriceResizeInstanceDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15751>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceResizeInstanceDisksRequest {
    /// 待操作的实例ID。可通过[ DescribeInstances ](https://cloud.tencent.com/document/api/213/15728)接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
    /// 待扩容的数据盘配置信息。只支持扩容非弹性数据盘[ DescribeDisks ](https://cloud.tencent.com/document/api/362/16315)接口返回值中的`Portable`为`false`表示非弹性）。数据盘容量单位：GB。最小扩容步长：10G。关于数据盘类型的选择请参考硬盘产品简介。可选数据盘类型受到实例类型`InstanceType`限制。另外允许扩容的最大容量也因数据盘类型的不同而有所差异。
    /// 您必须指定参数DataDisks与SystemDisk的其中一个，但不能同时指定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// 是否对运行中的实例选择强制关机。建议对运行中的实例先手动关机，然后再重置用户密码。取值范围： true：表示在正常关机失败后进行强制关机 false：表示在正常关机失败后不进行强制关机
    /// 默认取值：false。 强制关机的效果等同于关闭物理计算机的电源开关。强制关机可能会导致数据丢失或文件系统损坏，请仅在服务器不能正常关机时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_stop: Option<bool>,
    /// 待扩容的系统盘配置信息。只支持扩容云盘。 您必须指定参数DataDisks与SystemDisk的其中一个，但不能同时指定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
    /// 是否在线扩容
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resize_online: Option<bool>,
}

/// `InquiryPriceResizeInstanceDisksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15751>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceResizeInstanceDisksResponse {
    /// 该参数表示磁盘扩容成对应配置的价格。
    pub price: Option<Price>,
}

/// `InquiryPriceRunInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15726>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceRunInstancesRequest {
    /// 实例所在的位置。通过该参数可以指定实例所属可用区，所属项目等属性。
    /// 注：如果您不指定LaunchTemplate参数，则Placement为必选参数。若同时传递Placement和LaunchTemplate，则默认覆盖LaunchTemplate中对应的Placement的值。
    #[builder(into)]
    pub placement: Placement,
    /// 指定有效的 镜像 ID，格式形如 img-xxx 。镜像类型分为四种： 公共镜像 自定义镜像 共享镜像 服务市场镜像 可通过以下方式获取可用的镜像ID： 公共镜像 、 自定义镜像 、 共享镜像
    /// 的镜像ID可通过登录 控制台 查询； 服务镜像市场 的镜像ID可通过 云市场 查询。 通过调用接口 DescribeImages ，取返回信息中的 ImageId 字段。
    /// 注：如果您不指定LaunchTemplate参数，则ImageId为必选参数。若同时传递ImageId和LaunchTemplate，则默认覆盖LaunchTemplate中对应的ImageId的值。
    #[builder(into)]
    pub image_id: String,
    /// 实例 计费类型 。 PREPAID：预付费，即包年包月 POSTPAID_BY_HOUR：按小时后付费 SPOTPAID：竞价付费 默认值：POSTPAID_BY_HOUR。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_type: Option<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。若指定实例的付费模式为预付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 实例机型。不同实例机型指定了不同的资源规格。 对于付费模式为PREPAID或POSTPAID_BY_HOUR的实例创建，具体取值可通过调用接口
    /// DescribeInstanceTypeConfigs 来获得最新的规格表或参见 实例规格 描述。若不指定该参数，则系统将根据当前地域的资源售卖情况动态指定默认机型。
    /// 对于付费模式为CDHPAID的实例创建，该参数以"CDH_"为前缀，根据CPU和内存配置生成，具体形式为：CDH_XCXG，例如对于创建CPU为1核，内存为1G大小的专用宿主机的实例，该参数应该为CDH_1C1G。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<String>,
    /// 实例系统盘配置信息。若不指定该参数，则按照系统默认值进行分配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
    /// 实例数据盘配置信息。若不指定该参数，则默认不购买数据盘。支持购买的时候指定21块数据盘，其中最多包含1块LOCAL_BASIC数据盘或者LOCAL_SSD数据盘，最多包含20块CLOUD_BASIC数据盘、CLOUD_PREMIUM数据盘或者CLOUD_SSD数据盘。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// 私有网络相关信息配置。通过该参数可以指定私有网络的ID，子网ID等信息。若不指定该参数，则默认使用基础网络。若在此参数中指定了私有网络IP，那么InstanceCount参数只能为1。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 公网带宽相关信息设置。若不指定该参数，则默认公网带宽为0Mbps。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub internet_accessible: Option<InternetAccessible>,
    /// 购买实例数量。取值范围：\[1，100\]。默认取值：1。指定购买实例的数量不能超过用户所能购买的剩余配额数量，具体配额相关限制详见 CVM实例购买限制 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_count: Option<i64>,
    /// 实例显示名称。 不指定实例显示名称则默认显示‘未命名’。 购买多台实例，如果指定模式串 {R:x} ，表示生成数字 \[x, x+n-1\] ，其中 n 表示购买实例的数量，例如
    /// server_{R:3} ，购买1台时，实例显示名称为 server_3 ；购买2台时，实例显示名称分别为 server_3 ， server_4 。支持指定多个模式串 {R:x} 。
    /// 购买多台实例，如果不指定模式串，则在实例显示名称添加后缀 1、2...n ，其中 n 表示购买实例的数量，例如 server_ ，购买2台时，实例显示名称分别为 server_1 ，
    /// server_2 。 最多支持128个字符（包含模式串）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 实例登录设置。通过该参数可以设置实例的登录方式密码、密钥或保持镜像的原始登录设置。默认情况下会随机生成密码，并以站内信方式知会到用户。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的 SecurityGroupId
    /// 字段来获取。若不指定该参数，则绑定指定项目下的默认安全组，如默认安全组不存在则将自动创建。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认开启云监控、云安全服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 用于保证请求幂等性的字符串。该字符串由客户生成，需保证不同请求之间唯一，最大值不超过64个ASCII字符。若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 云服务器的主机名。 点号（.）和短横线（-）不能作为 HostName 的首尾字符，不能连续使用。 Windows 实例：主机名字符长度为\[2,
    /// 15\]，允许字母（不限制大小写）、数字和短横线（-）组成，不支持点号（.），不能全是数字。 其他类型（Linux 等）实例：主机名字符长度为\[2,
    /// 30\]，允许支持多个点号，点之间为一段，每段允许字母（不限制大小写）、数字和短横线（-）组成。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的资源实例，当前仅支持绑定标签到云服务器实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
    /// 实例的市场相关选项，如竞价实例相关参数
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_market_options: Option<InstanceMarketOptionsRequest>,
    /// 自定义metadata，支持创建 CVM 时添加自定义元数据键值对。 注：内测中 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Metadata>,
    /// 高性能计算集群ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_id: Option<String>,
    /// 描述了实例CPU拓扑结构的相关信息。若不指定该参数，则按系统资源情况决定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu_topology: Option<CpuTopology>,
    /// 实例启动模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub launch_template: Option<LaunchTemplate>,
    /// 多网卡参数信息。 此功能仅部分地区灰度开放，如需使用 请提交工单咨询
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_interfaces: Option<Vec<NetworkInterfaces>>,
}

/// `InquiryPriceRunInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15726>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceRunInstancesResponse {
    /// 该参数表示对应配置实例的价格。
    pub price: Option<Price>,
}

/// `InquiryPriceTerminateInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/58193>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceTerminateInstancesRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `InquiryPriceTerminateInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/58193>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceTerminateInstancesResponse {
    /// 退款详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_refunds_set: Vec<InstanceRefund>,
}

/// 描述实例的信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Instance {
    /// 实例所在的位置。
    pub placement: Option<Placement>,
    /// 实例 ID 。
    pub instance_id: Option<String>,
    /// 实例机型。
    pub instance_type: Option<String>,
    /// 实例的CPU核数，单位：核。
    pub cpu: Option<i64>,
    /// 实例内存容量，单位： GiB 。
    pub memory: Option<i64>,
    /// 实例业务状态。取值范围： NORMAL：表示正常状态的实例 EXPIRED：表示过期的实例 PROTECTIVELY_ISOLATED：表示被安全隔离的实例。
    pub restrict_state: Option<String>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 实例 计费类型 。取值范围： PREPAID：预付费，即包年包月 POSTPAID_BY_HOUR：按小时后付费 CDHPAID：独享子机（基于专用宿主机创建，宿主机部分的资源不收费）
    /// SPOTPAID：竞价付费 CDCPAID：专用集群付费
    pub instance_charge_type: Option<String>,
    /// 实例系统盘信息。
    pub system_disk: Option<SystemDisk>,
    /// 实例数据盘信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub data_disks: Vec<DataDisk>,
    /// 实例主网卡的内网 IP 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub private_ip_addresses: Vec<String>,
    /// 实例主网卡的公网 IP 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub public_ip_addresses: Vec<String>,
    /// 实例带宽信息。
    pub internet_accessible: Option<InternetAccessible>,
    /// 实例所属虚拟私有网络信息。
    pub virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 生产实例所使用的镜像 ID 。
    pub image_id: Option<String>,
    /// 自动续费标识。取值范围： NOTIFY_AND_MANUAL_RENEW ：表示通知即将过期，但不自动续费 NOTIFY_AND_AUTO_RENEW ：表示通知即将过期，而且自动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW ：表示不通知即将过期，也不自动续费。 注意：后付费模式本项为null
    pub renew_flag: Option<String>,
    /// 创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。格式为： YYYY-MM-DDThh:mm:ssZ 。
    pub created_time: Option<String>,
    /// 到期时间。按照 ISO8601 标准表示，并且使用 UTC 时间。格式为： YYYY-MM-DDThh:mm:ssZ 。注意：后付费模式本项为null
    pub expired_time: Option<String>,
    /// 操作系统名称。
    pub os_name: Option<String>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的sgId字段来获取。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub security_group_ids: Vec<String>,
    /// 实例登录设置。目前只返回实例所关联的密钥。
    pub login_settings: Option<LoginSettings>,
    /// 实例状态。状态类型详见 实例状态表
    pub instance_state: Option<String>,
    /// 实例关联的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 实例的关机计费模式。 取值范围： KEEP_CHARGING：关机继续收费 STOP_CHARGING：关机停止收费
    /// NOT_APPLICABLE：实例处于非关机状态或者不适用关机停止计费的条件
    pub stop_charging_mode: Option<String>,
    /// 实例全局唯一ID
    pub uuid: Option<String>,
    /// 实例的最新操作。例：StopInstances、ResetInstance。
    pub latest_operation: Option<String>,
    /// 实例的最新操作状态。取值范围： SUCCESS：表示操作成功 OPERATING：表示操作执行中 FAILED：表示操作失败
    pub latest_operation_state: Option<String>,
    /// 实例最新操作的唯一请求 ID。
    pub latest_operation_request_id: Option<String>,
    /// 实例的IPv6地址。
    #[serde(
        rename = "IPv6Addresses",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ipv6_addresses: Vec<String>,
    /// CAM角色名。
    pub cam_role_name: Option<String>,
    /// 高性能计算集群 ID 。
    pub hpc_cluster_id: Option<String>,
    /// 高性能计算集群 IP 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rdma_ip_addresses: Vec<String>,
    /// 实例所在的专用集群 ID 。
    pub dedicated_cluster_id: Option<String>,
    /// 实例隔离类型。取值范围： ARREAR：表示欠费隔离 EXPIRE：表示到期隔离 MANMADE：表示主动退还隔离 NOTISOLATED：表示未隔离
    pub isolated_source: Option<String>,
    /// 置放群组列表(目前仅支持一个)
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disaster_recover_group_ids: Vec<String>,
    /// GPU信息。如果是gpu类型子机，该值会返回GPU信息，如果是其他类型子机则不返回。
    pub gpu_info: Option<GPUInfo>,
    /// 实例的操作系统许可类型，默认为TencentCloud
    pub license_type: Option<String>,
    /// 实例销毁保护标志，表示是否允许通过api接口删除实例。取值范围： true：表示开启实例保护，不允许通过api接口删除实例 false：表示关闭实例保护，允许通过api接口删除实例
    /// 默认取值：false。
    pub disable_api_termination: Option<bool>,
    /// 实例主机名。
    pub host_name: Option<String>,
    /// 默认登录用户。
    pub default_login_user: Option<String>,
    /// 默认登录端口。
    pub default_login_port: Option<i64>,
    /// 实例的最新操作错误信息。
    pub latest_operation_error_msg: Option<String>,
    /// 实例是否开启巨型帧
    pub enable_jumbo_frame: Option<bool>,
    /// 自定义metadata，本参数对应创建 CVM时指定的Metadata 信息。 注：内测中 。
    pub metadata: Option<Metadata>,
    /// 实例绑定的公网IPv6地址。
    #[serde(
        rename = "PublicIPv6Addresses",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub public_ipv6_addresses: Vec<String>,
    /// 描述了实例CPU拓扑结构的相关信息。
    pub cpu_topology: Option<CpuTopology>,
    /// 分区置放群组的分区号，具体取决于所选置放群组的分区数量(功能灰度中)
    pub partition_number: Option<i64>,
    /// 逻辑超节点标识
    pub super_node_id: Option<String>,
}

/// 实例属性
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceAttribute {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 实例属性信息。
    pub attributes: Option<Attribute>,
}

/// 描述实例的机型族配置信息 形如：{'InstanceFamilyName': '标准型S1', 'InstanceFamily': 'S1'}、{'InstanceFamilyName':
/// '网络优化型N1', 'InstanceFamily': 'N1'}、{'InstanceFamilyName': '高IO型I1', 'InstanceFamily': 'I1'}等。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceFamilyConfig {
    /// 机型族名称的中文全称。
    pub instance_family_name: Option<String>,
    /// 机型族名称的英文简称。
    pub instance_family: Option<String>,
}

/// 描述退款详情。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceRefund {
    /// 实例Id。
    pub instance_id: Option<String>,
    /// 退款数额。
    pub refunds: Option<f64>,
    /// 退款详情。
    pub price_detail: Option<String>,
}

/// 描述实例的状态。状态类型详见实例状态表
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceStatus {
    /// 实例`ID`。
    pub instance_id: Option<String>,
    /// 实例状态。取值范围： PENDING：表示创建中 LAUNCH_FAILED：表示创建失败 RUNNING：表示运行中 STOPPED：表示关机 STARTING：表示开机中
    /// STOPPING：表示关机中 REBOOTING：表示重启中 SHUTDOWN：表示停止待销毁 TERMINATING：表示销毁中 ENTER_RESCUE_MODE：表示进入救援模式
    /// RESCUE_MODE：表示在救援模式中 EXIT_RESCUE_MODE：表示退出救援模式 ENTER_SERVICE_LIVE_MIGRATE：表示进入在线服务迁移
    /// SERVICE_LIVE_MIGRATE：表示在线服务迁移中 EXIT_SERVICE_LIVE_MIGRATE：表示退出在线服务迁移。
    pub instance_state: Option<String>,
}

/// 描述实例机型配置信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceTypeConfig {
    /// 可用区。
    pub zone: Option<String>,
    /// 实例机型。
    pub instance_type: Option<String>,
    /// 实例机型系列。
    pub instance_family: Option<String>,
    /// GPU核数，单位：核。
    pub gpu: Option<i64>,
    /// CPU核数，单位：核。
    pub cpu: Option<i64>,
    /// 内存容量，单位： GiB 。
    pub memory: Option<i64>,
    /// FPGA核数，单位：核。
    pub fpga: Option<i64>,
    /// 实例机型映射的物理GPU卡数，单位：卡。vGPU卡型小于1，直通卡型大于等于1。vGPU是通过分片虚拟化技术，将物理GPU卡重新划分，同一块GPU卡经虚拟化分割后可分配至不同的实例使用。直通卡型会将GPU设备直接挂载给实例使用。
    pub gpu_count: Option<f64>,
    /// 实例GPU类型
    pub gpu_type: Option<String>,
    /// 实例GPU单块显存,单位：GiB。
    pub gpu_memory: Option<f64>,
}

/// 描述实例机型配置信息及状态信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceTypeConfigStatus {
    /// 状态描述
    pub status: Option<String>,
    /// 状态描述信息
    pub message: Option<String>,
    /// 配置信息
    pub instance_type_config: Option<InstanceTypeConfig>,
}

/// 描述实例机型配额信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceTypeQuotaItem {
    /// 可用区。
    pub zone: Option<String>,
    /// 实例机型。
    pub instance_type: Option<String>,
    /// 实例计费模式。取值范围： PREPAID：表示预付费，即包年包月 POSTPAID_BY_HOUR：表示后付费，即按量计费
    /// CDHPAID：表示[专用宿主机](https://cloud.tencent.com/document/product/416)付费，即只对`专用宿主机`计费，不对`专用宿主机`上的实例计费。 SPOTPAID：表示竞价实例付费。
    pub instance_charge_type: Option<String>,
    /// 网卡类型，例如：25代表25G网卡
    pub network_card: Option<i64>,
    /// 扩展属性。
    pub externals: Option<Externals>,
    /// 实例的CPU核数，单位：核。
    pub cpu: Option<i64>,
    /// 实例内存容量，单位：`GB`。
    pub memory: Option<i64>,
    /// 实例机型系列。
    pub instance_family: Option<String>,
    /// 机型名称。
    pub type_name: Option<String>,
    /// 本地磁盘规格列表。当该参数返回为空值时，表示当前情况下无法创建本地盘。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub local_disk_type_list: Vec<LocalDiskType>,
    /// 实例是否售卖。取值范围： SELL：表示实例可购买 SOLD_OUT：表示实例已售罄。
    pub status: Option<String>,
    /// 实例的售卖价格。
    pub price: Option<ItemPrice>,
    /// 售罄原因。
    pub sold_out_reason: Option<String>,
    /// 内网带宽，单位Gbps。
    pub instance_bandwidth: Option<f64>,
    /// 网络收发包能力，单位万PPS。
    pub instance_pps: Option<i64>,
    /// 本地存储块数量。
    pub storage_block_amount: Option<i64>,
    /// 处理器型号。
    pub cpu_type: Option<String>,
    /// 实例的GPU数量。
    pub gpu: Option<i64>,
    /// 实例的FPGA数量。
    pub fpga: Option<i64>,
    /// 实例备注信息。
    pub remark: Option<String>,
    /// 实例机型映射的物理GPU卡数，单位：卡。vGPU卡型小于1，直通卡型大于等于1。vGPU是通过分片虚拟化技术，将物理GPU卡重新划分，同一块GPU卡经虚拟化分割后可分配至不同的实例使用。直通卡型会将GPU设备直接挂载给实例使用。
    pub gpu_count: Option<f64>,
    /// 实例的CPU主频信息
    pub frequency: Option<String>,
    /// 描述库存情况。取值范围： EnoughStock：表示对应库存非常充足 NormalStock：表示对应库存供应有保障 UnderStock：表示对应库存即将售罄
    /// WithoutStock：表示对应库存已经售罄
    pub status_category: Option<String>,
}

/// 实例启动模板，通过该参数可使用实例模板中的预设参数创建实例。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LaunchTemplate {
    /// 实例启动模板ID，通过该参数可使用实例模板中的预设参数创建实例。
    #[builder(into)]
    pub launch_template_id: Option<String>,
    /// 实例启动模板版本号，若给定，新实例启动模板将基于给定的版本号创建
    #[builder(into)]
    pub launch_template_version: Option<u64>,
}

/// 本地磁盘规格
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LocalDiskType {
    /// 本地磁盘类型。
    pub r#type: Option<String>,
    /// 本地磁盘属性。
    pub partition_type: Option<String>,
    /// 本地磁盘最小值。
    pub min_size: Option<i64>,
    /// 本地磁盘最大值。
    pub max_size: Option<i64>,
    /// 购买时本地盘是否为必选。取值范围： REQUIRED：表示必选 OPTIONAL：表示可选。
    pub required: Option<String>,
}

/// `ModifyInstanceDiskTypeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/65850>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstanceDiskTypeRequest {
    /// 待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
    /// 实例数据盘配置信息，只需要指定要转换的目标云硬盘的介质类型，指定DiskType的值，当前只支持一个数据盘转化。只支持CDHPAID类型实例指定CdcId参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// 实例系统盘配置信息，只需要指定要转换的目标云硬盘的介质类型，指定DiskType的值。只支持CDHPAID类型实例指定CdcId参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
}

/// `ModifyInstancesAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15739>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesAttributeRequest {
    /// 一个或多个待操作的实例ID。可通过 DescribeInstances API返回值中的 InstanceId 获取。每次请求允许操作的实例数量上限是100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 修改后实例名称。可任意命名，但不得超过60个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 提供给实例使用的用户数据，需要以 base64 方式编码，支持的最大数据大小为 16 KB。关于获取此参数的详细介绍，请参阅 Windows 和 Linux 启动时运行命令。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub user_data: Option<SecretString>,
    /// 指定实例的修改后的安全组Id列表，子机将重新关联指定列表的安全组，原本关联的安全组会被解绑。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_groups: Option<Vec<String>>,
    /// 给实例绑定用户角色，传空值为解绑操作
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cam_role_name: Option<String>,
    /// 修改后实例的主机名。 点号（.）和短横线（-）不能作为 HostName 的首尾字符，不能连续使用。 Windows 实例：主机名字符长度为\[2,
    /// 15\]，允许字母（不限制大小写）、数字和短横线（-）组成，不支持点号（.），不能全是数字。 其他类型（Linux 等）实例：主机名字符长度为\[2,
    /// 60\]，允许支持多个点号，点之间为一段，每段允许字母（不限制大小写）、数字和短横线（-）组成。 注意点：修改主机名后实例会立即重启，重启后新的主机名生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 实例销毁保护标志，表示是否允许通过api接口删除实例。取值范围： true：表示开启实例保护，不允许通过api接口删除实例 false：表示关闭实例保护，允许通过api接口删除实例
    /// 默认取值：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_api_termination: Option<bool>,
    /// 角色类别，与CamRoleName搭配使用，该值可从CAM DescribeRoleList 或 GetRole
    /// 接口返回RoleType字段获取，当前只接受user、system和service_linked三种类别。
    /// 举例：一般CamRoleName中包含“LinkedRoleIn”（如TKE_QCSLinkedRoleInPrometheusService）时，DescribeRoleList和GetRole返回的RoleType为service_linked，则本参数也需要传递service_linked。
    /// 该参数默认值为user，若CameRoleName为非service_linked类型，本参数可不传递。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cam_role_type: Option<String>,
    /// 修改实例主机名是否自动重启实例，不传默认自动重启。 true: 修改主机名，并自动重启实例； false: 修改主机名，不自动重启实例，需要手动重启使新主机名生效。
    /// 注意点：本参数仅对修改主机名生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_reboot: Option<bool>,
    /// 实例是否开启巨型帧，取值范围： true：表示实例开启巨型帧，只有支持巨型帧的机型可设置为true。 false：表示实例关闭巨型帧，只有支持巨型帧的机型可设置为false。
    /// 支持巨型帧的实例规格： 实例规格
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_jumbo_frame: Option<bool>,
}

impl ModifyInstancesAttributeRequest {
    /// 暴露实例自定义数据明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn user_data(&self) -> Option<&str> {
        expose_option_secret(&self.user_data)
    }
}

/// `ModifyInstancesChargeTypeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/17964>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesChargeTypeRequest {
    /// 一个或多个待操作的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/213/15728)接口返回值中的`InstanceId`获取。每次请求批量实例的上限为20。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 修改后实例[计费类型](https://cloud.tencent.com/document/product/213/2180)。 PREPAID：预付费，即包年包月。 POSTPAID_BY_HOUR：后付费，即按量付费。
    #[builder(into)]
    pub instance_charge_type: String,
    /// 修改后预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。 若指定实例的付费模式为预付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 是否同时切换弹性数据云盘计费模式。取值范围： true：表示切换弹性数据云盘计费模式 false：表示不切换弹性数据云盘计费模式 默认取值：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub modify_portable_data_disk: Option<bool>,
}

/// `ModifyInstancesDisasterRecoverGroupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/115717>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesDisasterRecoverGroupRequest {
    /// 一个或多个待操作的实例ID。可通过 DescribeInstances 接口返回值中的 InstanceId 获取。每次请求批量实例的上限为100
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 是否强制更换实例宿主机。取值范围： true：表示允许实例更换宿主机，允许重启实例。本地盘子机不支持指定此参数。
    /// false：不允许实例更换宿主机，只在当前宿主机上加入置放群组。这可能导致更换置放群组失败。 默认取值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force: Option<bool>,
    /// 置放群组id列表(目前仅支持指定一个)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disaster_recover_group_ids: Option<Vec<String>>,
    /// 分区置放群组的分区Id，取值范围：1-10，具体取决于所选置放群组的分区数量，如果选中的置放群组是分区置放群组，该值不传默认随机(该功能灰度中)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_number: Option<i64>,
}

/// `ModifyInstancesProjectRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15746>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesProjectRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) API返回值中的`InstanceId`获取。每次请求允许操作的实例数量上限是100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 项目ID。项目可以使用[ AddProject ](https://cloud.tencent.com/document/api/651/81952)接口创建。可通过[ DescribeProject ](https://cloud.tencent.com/document/api/651/78725) 接口返回值中的`projectId`获取。后续使用[DescribeInstances](https://cloud.tencent.com/document/api/213/15728)接口查询实例时，项目ID可用于过滤结果。
    #[builder(into)]
    pub project_id: i64,
}

/// `ModifyInstancesRenewFlagRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15752>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstancesRenewFlagRequest {
    /// 一个或多个待操作的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/213/15728) API返回值中的`InstanceId`获取。每次请求允许操作的实例数量上限是100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 自动续费标识。取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不通知过期不自动续费
    /// 若该参数指定为NOTIFY_AND_AUTO_RENEW，在账户余额充足的情况下，实例到期后将按月自动续费。
    #[builder(into)]
    pub renew_flag: String,
}

/// 描述了单台实例操作次数限制
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OperationCountLimit {
    /// 实例操作。取值范围： `INSTANCE_DEGRADE`：降配操作 `INTERNET_CHARGE_TYPE_CHANGE`：修改网络带宽计费模式
    pub operation: Option<String>,
    /// 实例ID。
    pub instance_id: Option<String>,
    /// 当前已使用次数，如果返回值为-1表示该操作无次数限制。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub current_count: i64,
    /// 操作次数最高额度，如果返回值为-1表示该操作无次数限制，如果返回值为0表示不支持调整配置。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub limit_count: i64,
}

/// 后付费实例配额
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PostPaidQuota {
    /// 累计已使用配额
    pub used_quota: Option<u64>,
    /// 剩余配额
    pub remaining_quota: Option<u64>,
    /// 总配额
    pub total_quota: Option<u64>,
    /// 可用区
    pub zone: Option<String>,
}

/// 预付费实例配额
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PrePaidQuota {
    /// 当月已使用配额
    pub used_quota: Option<u64>,
    /// 单次购买最大数量
    pub once_quota: Option<u64>,
    /// 剩余配额
    pub remaining_quota: Option<u64>,
    /// 总配额
    pub total_quota: Option<u64>,
    /// 可用区
    pub zone: Option<String>,
}

/// `ProgramFpgaImageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/68353>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ProgramFpgaImageRequest {
    /// 实例的ID信息。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
    /// FPGA镜像文件的COS URL地址。
    #[builder(into)]
    pub fpga_url: String,
    /// 实例上FPGA卡的DBDF号，不填默认烧录FPGA镜像到实例所拥有的所有FPGA卡。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dbd_fs: Option<Vec<String>>,
    /// 试运行，不会执行实际的烧录动作，默认为False。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
}

/// `PurchaseResourcePoolPacksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129950>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PurchaseResourcePoolPacksRequest {
    /// 实例资源池预扣包所在可用区。形如：ap-guangzhou-6。可通过[DescribeZones](https://cloud.tencent.com/document/product/213/15707)接口获取可用区列表。
    #[builder(into)]
    pub zone: String,
    /// 实例资源池预扣包的规格，仅支持半整机/整机规格。形如：SA9.96XLARGE1152（SA9半整机）。
    #[builder(into)]
    pub instance_type: String,
    /// 实例资源池预扣包的数量。1个数量代表1个半整机/整机资源池。取值范围：1-100。
    #[builder(into)]
    pub instance_count: u64,
    /// 实例资源池预扣包的时长，单位：月。取值范围：1-60。
    #[builder(into)]
    pub period: u64,
    /// 实例资源池类型。取值范围： EXCLUSIVE：独享（默认值） SHARED：共享 注意：第一期仅支持EXCLUSIVE类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_pool_pack_type: Option<String>,
    /// 自动放置开关，默认开启（true）。 开启：在不指定实例资源池创建实例时，系统会在开启了该能力的实例资源池里寻找合适的池子创建实例。
    /// 关闭：在不指定实例资源池创建实例时，系统不会在该池子里创建实例，只有在指定实例资源池创建实例时，指定了该池子的ID，才允许在池子内创建实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_placement: Option<bool>,
    /// 实例资源池的名称。长度限制：1-60个字符，支持中文、英文、数字、连接线"-"、下划线"_"。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dedicated_resource_pool_pack_name: Option<String>,
    /// 自动续费标识。取值范围： NOTIFY_AND_AUTO_RENEW：通知过期且自动续费 NOTIFY_AND_MANUAL_RENEW：通知过期不自动续费（默认值）
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW：不通知过期不自动续费
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_flag: Option<String>,
    /// 试运行，用于校验请求参数是否正确。默认为false。
    /// true：发送检查请求，不会创建实例资源池。检查项包括是否填写了必需参数，请求格式，业务限制等。如果检查不通过，则返回对应错误码；如果检查通过，则返回RequestId。
    /// false（默认值）：发送正常请求，通过检查后直接创建实例资源池。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
}

/// `PurchaseResourcePoolPacksResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129950>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PurchaseResourcePoolPacksResponse {
    /// 创建的实例资源池ID列表。形如：rpp-39kj2fsb。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dedicated_resource_pack_id_set: Vec<String>,
}

/// `RebootInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15742>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RebootInstancesRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 关机类型。取值范围： SOFT：表示软关机 HARD：表示硬关机 SOFT_FIRST：表示优先软关机，失败再执行硬关机 默认取值：SOFT。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stop_type: Option<String>,
}

/// `RenewInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15740>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RenewInstancesRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的续费时长、是否设置自动续费等属性。 包年包月实例该参数为必传参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 是否续费弹性数据盘。取值范围： true：表示续费包年包月实例同时续费其挂载的弹性数据盘 false：表示续费包年包月实例同时不再续费其挂载的弹性数据盘 默认取值：true。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_portable_data_disk: Option<bool>,
}

/// `ResetInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15724>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetInstanceRequest {
    /// 实例ID。可通过 DescribeInstances API返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 指定有效的 镜像 ID，格式形如 img-xxx 。镜像类型分为四种： 公共镜像 自定义镜像 共享镜像 服务市场镜像 可通过以下方式获取可用的镜像ID： 公共镜像 、 自定义镜像 、 共享镜像
    /// 的镜像ID可通过登录 控制台 查询； 服务镜像市场 的镜像ID可通过 云市场 查询。 通过调用接口 DescribeImages ，取返回信息中的 ImageId 字段。
    /// 默认取值：默认使用当前镜像。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_id: Option<String>,
    /// 实例系统盘配置信息。系统盘为云盘的实例可以通过该参数指定重装后的系统盘大小来实现对系统盘的扩容操作。系统盘大小只支持扩容不支持缩容；重装只支持修改系统盘的大小，不能修改系统盘的类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
    /// 实例登录设置。通过该参数可以设置实例的登录方式密码、密钥或保持镜像的原始登录设置。默认情况下会随机生成密码，并以站内信方式知会到用户。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认公共镜像开启云监控、云安全服务；自定义镜像与镜像市场镜像默认不开启云监控，云安全服务，而使用镜像里保留的服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 重装系统时，可以指定修改实例的主机名。 点号（.）和短横线（-）不能作为 HostName 的首尾字符，不能连续使用。 Windows 实例：主机名字符长度为\[2,
    /// 15\]，允许字母（不限制大小写）、数字和短横线（-）组成，不支持点号（.），不能全是数字。 其他类型（Linux 等）实例：主机名字符长度为\[2,
    /// 60\]，允许支持多个点号，点之间为一段，每段允许字母（不限制大小写）、数字和短横线（-）组成。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 提供给实例使用的用户数据，需要以 base64 方式编码，支持的最大数据大小为 16KB。关于获取此参数的详细介绍，请参阅 Windows 和 Linux 启动时运行命令。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub user_data: Option<SecretString>,
}

impl ResetInstanceRequest {
    /// 暴露实例自定义数据明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn user_data(&self) -> Option<&str> {
        expose_option_secret(&self.user_data)
    }
}

/// `ResetInstancesPasswordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15736>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetInstancesPasswordRequest {
    /// 一个或多个待操作的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/213/15728) API返回值中的`InstanceId`获取。每次请求允许操作的实例数量上限是100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 重置后的实例登录密码。不同操作系统类型密码复杂度限制不一样，具体如下：Linux 实例密码必须8-30位，推荐使用12位以上密码，不能以“/”开头，至少包含以下字符中的三种不同字符，字符种类：
    /// 小写字母：\[a-z\] 大写字母：\[A-Z\] 数字：0-9 特殊字符： ()\`\~!@#$%^&\*-+=\_|{}\[\]:;'<\>,.?/Windows
    /// 实例密码必须12\~30位，不能以“/”开头且不包括用户名，至少包含以下字符中的三种不同字符 小写字母：\[a-z\] 大写字母：\[A-Z\] 数字： 0-9
    /// 特殊字符：()\`\~!@#$%^&\*-+=\_|{}\[\]:;' <\>,.?/ 如果实例即包含 `Linux` 实例又包含 `Windows` 实例，则密码复杂度限制按照
    /// `Windows` 实例的限制。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub password: SecretString,
    /// 待重置密码的实例操作系统的用户名。不得超过64个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub user_name: Option<String>,
    /// 是否对运行中的实例选择强制关机。建议对运行中的实例先手动关机，然后再重置用户密码。取值范围： true：表示在正常关机失败后进行强制关机 false：表示在正常关机失败后不进行强制关机
    /// 默认取值：false。 强制关机的效果等同于关闭物理计算机的电源开关。强制关机可能会导致数据丢失或文件系统损坏，请仅在服务器不能正常关机时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_stop: Option<bool>,
}

impl ResetInstancesPasswordRequest {
    /// 暴露重置后的实例登录密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> &str {
        self.password.expose_secret()
    }
}

/// `ResetInstancesTypeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15744>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetInstancesTypeRequest {
    /// 一个或多个待操作的实例ID。可通过 DescribeInstances 接口返回值中的 InstanceId 获取。本接口目前仅支持每次操作1个实例。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 调整后的实例机型。不同实例机型指定了不同的资源规格，具体取值可通过调用接口 DescribeInstanceTypeConfigs 来获得最新的规格表或参见 实例类型 描述。
    #[builder(into)]
    pub instance_type: String,
    /// 是否对运行中的实例选择强制关机。建议对运行中的实例先手动关机。取值范围： true：表示在正常关机失败后进行强制关机 false：表示在正常关机失败后不进行强制关机 默认取值：false。
    /// 强制关机的效果等同于关闭物理计算机的电源开关。强制关机可能会导致数据丢失或文件系统损坏，请仅在服务器不能正常关机时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_stop: Option<bool>,
}

/// `ResizeInstanceDisksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15731>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResizeInstanceDisksRequest {
    /// 待操作的实例ID。可通过[ DescribeInstances ](https://cloud.tencent.com/document/api/213/15728)接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_id: String,
    /// 待扩容的数据盘配置信息，仅支持指定待扩容盘的目的容量。只支持扩容非弹性数据盘（[ DescribeDisks ](https://cloud.tencent.com/document/api/362/16315)接口返回值中的`Portable`为`false`表示非弹性）。数据盘容量单位：GiB。最小扩容步长：10GiB。关于数据盘类型的选择请参考[硬盘产品简介](https://cloud.tencent.com/document/product/362/2353)。可选数据盘类型受到实例类型`InstanceType`限制。另外允许扩容的最大容量也因数据盘类型的不同而有所差异。
    /// 您必须指定参数DataDisks与SystemDisk的其中一个，但不能同时指定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// 是否对运行中的实例选择强制关机。建议对运行中的实例先手动关机，然后再扩容实例磁盘。取值范围： true：表示在正常关机失败后进行强制关机 false：表示在正常关机失败后不进行强制关机
    /// 默认取值：false。 强制关机的效果等同于关闭物理计算机的电源开关。强制关机可能会导致数据丢失或文件系统损坏，请仅在服务器不能正常关机时使用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub force_stop: Option<bool>,
    /// 待扩容的系统盘配置信息，仅支持指定待扩容盘的目的容量。只支持扩容云盘。 您必须指定参数DataDisks与SystemDisk的其中一个，但不能同时指定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
    /// 扩容云盘的方式是否为在线扩容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resize_online: Option<bool>,
}

/// 实例资源池容量
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourceCount {
    /// vCPU核数。
    pub cpu: Option<u64>,
    /// 内存大小，单位：GB。
    pub memory: Option<u64>,
    /// GPU数量。
    pub gpu: Option<u64>,
    /// 本地盘大小，单位：GB。
    pub disk: Option<u64>,
}

/// 实例资源池
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourcePoolPack {
    /// 实例资源池ID。形如：rpp-rn99mzt2。
    pub dedicated_resource_pack_id: Option<String>,
    /// 实例资源池的名称。
    pub dedicated_resource_pack_name: Option<String>,
    /// 实例资源池预扣包所在可用区。形如：ap-guangzhou-6。 返回项： 可用区列表
    pub zone: Option<String>,
    /// 实例资源池预扣包的规格，仅支持半整机/整机规格。形如：SA9.96XLARGE1152（SA9半整机）。
    pub instance_type: Option<String>,
    /// 实例资源池预扣包的实例类型。形如：SA9。
    pub instance_family: Option<String>,
    /// 实例资源池类型。 返回项：EXCLUSIVE (独享) | SHARED (共享)。
    pub resource_pool_pack_type: Option<String>,
    /// 实例资源池状态。 返回项：CREATING (创建中) | ACTIVE (运行中) | FAILED (创建失败) | RETIRED (已过期)。
    pub status: Option<String>,
    /// 实例资源池总容量。
    pub total_capacity: Option<ResourceCount>,
    /// 实例资源池剩余容量。
    pub available_capacity: Option<ResourceCount>,
    /// 底层物理机IP（已加密）。
    pub host_ip: Option<String>,
    /// 机架ID（已加密）。
    pub rack_id: Option<String>,
    /// 交换机ID（已加密）。
    pub switch_id: Option<String>,
    /// 自动放置开关状态。开启则在不指定实例资源池创建实例时，系统会在开启了该能力的实例资源池里寻找合适的池子创建实例。关闭则在不指定实例资源池创建实例时，系统不会在该池子里创建实例，只有在指定实例资源池创建实例时，指定了该池子的ID，才允许在池子内创建实例。
    pub auto_placement: Option<bool>,
    /// 自动续费标识。 返回项：NOTIFY_AND_AUTO_RENEW (通知且自动续费) | NOTIFY_AND_MANUAL_RENEW (通知不自动续费) |
    /// DISABLE_NOTIFY_AND_MANUAL_RENEW (不通知不自动续费)。
    pub renew_flag: Option<String>,
    /// 实例资源池预扣包创建时间。按照`ISO8601`标准表示，并且使用`UTC`时间。格式为：`YYYY-MM-DDThh:mm:ssZ`。
    pub start_time: Option<String>,
    /// 实例资源池到期时间。按照`ISO8601`标准表示，并且使用`UTC`时间。格式为：`YYYY-MM-DDThh:mm:ssZ`。
    pub end_time: Option<String>,
}

/// 描述实例资源池内已创建实例的信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourcePoolPackInstance {
    /// 实例资源池ID。形如：rpp-fb7bzcyt。
    pub dedicated_resource_pack_id: Option<String>,
    /// 实例资源池内的实例ID列表。形如：\["ins-5u8lxsum"\]。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_id_set: Vec<String>,
    /// 实例族。形如：SA9。
    pub instance_family: Option<String>,
    /// 实例规格。形如：SA9.96XLARGE1152。
    pub instance_type: Option<String>,
    /// 可用区。形如：ap-guangzhou-6。
    pub zone: Option<String>,
}

/// `RunInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15730>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RunInstancesRequest {
    /// 实例 计费类型 。 PREPAID：预付费，即包年包月 POSTPAID_BY_HOUR：按小时后付费 CDHPAID：独享子机（基于专用宿主机创建，宿主机部分的资源不收费）
    /// SPOTPAID：竞价付费 CDCPAID：专用集群付费 默认值：POSTPAID_BY_HOUR。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_type: Option<String>,
    /// 预付费模式，即包年包月相关参数设置。通过该参数可以指定包年包月实例的购买时长、是否设置自动续费等属性。若指定实例的付费模式为预付费则该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 实例所在的位置。通过该参数可以指定实例所属可用区，所属项目，所属宿主机（在专用宿主机上创建子机时指定）等属性。
    /// 注：如果您不指定LaunchTemplate参数，则Placement为必选参数。若同时传递Placement和LaunchTemplate，则默认覆盖LaunchTemplate中对应的Placement的值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub placement: Option<Placement>,
    /// 实例机型。不同实例机型指定了不同的资源规格。 对于付费模式为PREPAID或POSTPAID_BY_HOUR的实例创建，具体取值可通过调用接口
    /// DescribeInstanceTypeConfigs 来获得最新的规格表或参见 实例规格 描述。若不指定该参数，则系统将根据当前地域的资源售卖情况动态指定默认机型。
    /// 对于付费模式为CDHPAID的实例创建，该参数以"CDH_"为前缀，根据CPU和内存配置生成，具体形式为：CDH_XCXG，例如对于创建CPU为1核，内存为1G大小的专用宿主机的实例，该参数应该为CDH_1C1G。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<String>,
    /// 指定有效的 镜像 ID，格式形如 img-xxx 。镜像类型分为四种： 公共镜像 自定义镜像 共享镜像 服务市场镜像 可通过以下方式获取可用的镜像ID： 公共镜像 、 自定义镜像 、 共享镜像
    /// 的镜像ID可通过登录 控制台 查询； 服务镜像市场 的镜像ID可通过 云市场 查询。 通过调用接口 DescribeImages
    /// ，传入InstanceType获取当前机型支持的镜像列表，取返回信息中的 ImageId 字段。
    /// 注：如果您不指定LaunchTemplate参数，则ImageId为必选参数。若同时传递ImageId和LaunchTemplate，则默认覆盖LaunchTemplate中对应的ImageId的值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub image_id: Option<String>,
    /// 实例系统盘配置信息。若不指定该参数，则按照系统默认值进行分配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub system_disk: Option<SystemDisk>,
    /// 实例数据盘配置信息。若不指定该参数，则默认不购买数据盘。支持购买的时候指定21块数据盘，其中最多包含1块LOCAL_BASIC数据盘或者LOCAL_SSD数据盘，最多包含20块CLOUD_BASIC数据盘、CLOUD_PREMIUM数据盘或者CLOUD_SSD数据盘。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_disks: Option<Vec<DataDisk>>,
    /// 私有网络相关信息配置。通过该参数可以指定私有网络的ID，子网ID等信息。若在此参数中指定了私有网络IP，即表示每个实例的主网卡IP；同时，InstanceCount参数必须与私有网络IP的个数一致且不能大于20。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_private_cloud: Option<VirtualPrivateCloud>,
    /// 公网带宽相关信息设置。若不指定该参数，则默认公网带宽为0Mbps。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub internet_accessible: Option<InternetAccessible>,
    /// 购买实例数量。包年包月实例取值范围：\[1，500\]，按量计费实例取值范围：\[1，500\]。默认取值：1。指定购买实例的数量不能超过用户所能购买的剩余配额数量，具体配额相关限制详见
    /// CVM实例购买限制 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_count: Option<i64>,
    /// 指定创建实例的最小数量，取值范围为不大于InstanceCount的正整数。 指定最小数量时，承诺最少创建MinCount台实例，并尽量创建InstanceCount台实例。
    /// 库存不足以满足最小数量时，API 会返回库存不足最小数量的错误信息。 仅对支持部分发货的账号、区域和计费模式（包年包月、按量计费、竞价实例、按量包销）生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub min_count: Option<i64>,
    /// 实例显示名称。 不指定实例显示名称则默认显示‘未命名’。 最多支持128个字符（含模式串）。 购买多台实例时： 指定模式串 {R:x}：表示生成数字序列 \[x, x+n-1\]，其中
    /// n为购买实例的数量。例如：输入 server_{R:3}，购买1台时，实例显示名称为 server_3；购买2台时，实例显示名称分别为 server_3、server_4。 指定模式串
    /// {R:x,F:y}：y表示固定位数（可选），取值范围为 \[0,8\]，默认值 0表示不固定位数（等效于
    /// {R:x}）。不足位时自动补零，例如：输入server_{R:3,F:3}，购买2台时，实例显示名称为 server_003、server_004。；若数字位数超过 y（如
    /// {R:99,F:2}），以实际位数为准，例如：app_{R:99,F:2}，购买2台时，实例显示名称为 app_99、app_100。 模式串需严格遵循 {R:x,F:y}或
    /// {R:x}格式，无效格式（如 {}）视为普通文本。支持多个模式串。 未指定模式串：实例显示名称添加后缀 1、2...n，其中n表示购买实例的数量，例如 server_购买2台时生成
    /// server_1、server_2。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 实例登录设置。通过该参数可以设置实例的登录方式密码、密钥或保持镜像的原始登录设置。默认情况下会随机生成密码，并以站内信方式知会到用户。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub login_settings: Option<LoginSettings>,
    /// 实例所属安全组。该参数可以通过调用 DescribeSecurityGroups 的返回值中的 SecurityGroupId
    /// 字段来获取。若不指定该参数，则绑定指定项目下的默认安全组，如默认安全组不存在则将自动创建。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_ids: Option<Vec<String>>,
    /// 增强服务。通过该参数可以指定是否开启云安全、云监控等服务。若不指定该参数，则默认公共镜像开启云监控、云安全服务；自定义镜像与镜像市场镜像默认不开启云监控，云安全服务，而使用镜像里保留的服务。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enhanced_service: Option<EnhancedService>,
    /// 用于保证请求幂等性的字符串。该字符串由客户生成，需保证不同请求之间唯一，最大值不超过64个ASCII字符。若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 实例主机名。 点号（.）和短横线（-）不能作为 HostName 的首尾字符，不能连续使用。 Windows 实例：主机名名字符长度为\[2,
    /// 15\]，允许字母（不限制大小写）、数字和短横线（-）组成，不支持点号（.），不能全是数字。 其他类型（Linux 等）实例：主机名字符长度为\[2,
    /// 60\]，允许支持多个点号，点之间为一段，每段允许字母（不限制大小写）、数字和短横线（-）组成。 购买多台实例时： 指定模式串 {R:x}：表示生成数字序列 \[x, x+n-1\]，其中
    /// n为购买实例的数量。例如：输入 server_{R:3}，购买1台时，实例主机名为 server_3；购买2台时，实例主机名分别为 server_3、server_4。 指定模式串
    /// {R:x,F:y}：y表示固定位数（可选），取值范围为 \[0,8\]，默认值 0表示不固定位数（等效于
    /// {R:x}）。不足位时自动补零，例如：输入server_{R:3,F:3}，购买2台时，实例主机名为 server_003、server_004。若数字位数超过 y（如
    /// {R:99,F:2}），以实际位数为准，例如：app_{R:99,F:2}，购买2台时，实例主机名为 app_99、app_100。 指定模式串
    /// {IP}：自动替换为实例的内网IP地址。例如：输入 node-{IP}，实例主机名为 node-10.0.12.8；支持与序号模式串混合使用，例如：输入
    /// web-{IP}-{R:1}，购买2台时，实例主机名分别为 web-10.0.12.8-1、web-10.0.12.9-2。 模式串需严格遵循 {R:x,F:y}、{R:x} 或 {IP}
    /// 格式，无效格式（如 {}）视为普通文本。支持多个模式串。 未指定模式串：实例主机名添加后缀 1、2...n，其中n表示购买实例的数量，例如 server_购买2台时生成
    /// server_1、server_2。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_name: Option<String>,
    /// 定时任务。通过该参数可以为实例指定定时任务，目前仅支持定时销毁。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub action_timer: Option<ActionTimer>,
    /// 置放群组id，仅支持指定一个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disaster_recover_group_ids: Option<Vec<String>>,
    /// 标签描述列表。通过指定该参数可以同时绑定标签到相应的云服务器、云硬盘实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_specification: Option<Vec<TagSpecification>>,
    /// 实例的市场相关选项，如竞价实例相关参数，若指定实例的付费模式为竞价付费但没有传递该参数时，默认按当前固定折扣价格出价。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_market_options: Option<InstanceMarketOptionsRequest>,
    /// 提供给实例使用的用户数据，需要以 base64 方式编码，支持的最大数据大小为 16KB。关于获取此参数的详细介绍，请参阅 Windows 和 Linux 启动时运行命令。
    /// 敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub user_data: Option<SecretString>,
    /// 自定义metadata，支持创建 CVM 时添加自定义元数据键值对。 注：内测中 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Metadata>,
    /// 是否只预检此次请求。 true：发送检查请求，不会创建实例。检查项包括是否填写了必需参数，请求格式，业务限制和云服务器库存。 如果检查不通过，则返回对应错误码；
    /// 如果检查通过，则返回RequestId. false（默认）：发送正常请求，通过检查后直接创建实例
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 描述了实例CPU拓扑结构的相关信息。若不指定该参数，则按系统资源情况决定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu_topology: Option<CpuTopology>,
    /// CAM角色名称。可通过 DescribeRoleList 接口返回值中的 RoleName 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cam_role_name: Option<String>,
    /// 高性能计算集群ID。若创建的实例为高性能计算实例，需指定实例放置的集群，否则不可指定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hpc_cluster_id: Option<String>,
    /// 实例启动模板。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub launch_template: Option<LaunchTemplate>,
    /// 指定专用集群创建。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dedicated_cluster_id: Option<String>,
    /// 指定CHC物理服务器来创建CHC云主机。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub chc_ids: Option<Vec<String>>,
    /// 分区置放群组的分区序号，具体取决于所选置放群组的分区数量，如果选中的置放群组是分区置放群组，该值不传默认随机。(功能灰度中)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_number: Option<i64>,
    /// 实例销毁保护标志，表示是否允许通过api接口删除实例。取值范围： true：表示开启实例保护，不允许通过api接口删除实例 false：表示关闭实例保护，允许通过api接口删除实例
    /// 默认取值：false。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disable_api_termination: Option<bool>,
    /// 实例是否开启巨型帧，取值范围： true：表示实例开启巨型帧，只有支持巨型帧的机型可设置为true。 false：表示实例关闭巨型帧，只有支持巨型帧的机型可设置为false。
    /// 支持巨型帧的实例规格： 实例规格
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_jumbo_frame: Option<bool>,
    /// 多网卡参数信息。 此功能仅部分地区灰度开放，如需使用 请提交工单咨询
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub network_interfaces: Option<Vec<NetworkInterfaces>>,
}

impl RunInstancesRequest {
    /// 暴露实例自定义数据明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn user_data(&self) -> Option<&str> {
        expose_option_secret(&self.user_data)
    }
}

/// `RunInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15730>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RunInstancesResponse {
    /// 当通过本接口来创建实例时会返回该参数，表示一个或多个实例 ID 。返回实例 ID 列表并不代表实例创建成功，可根据 DescribeInstances
    /// 接口查询返回的InstancesSet中对应实例的 ID 的状态来判断创建是否完成；如果实例状态由“PENDING(创建中)”变为“RUNNING(运行中)”，则为创建成功。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_id_set: Vec<String>,
}

/// 竞价实例配额
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SpotPaidQuota {
    /// 已使用配额，单位：vCPU核心数
    pub used_quota: Option<u64>,
    /// 剩余配额，单位：vCPU核心数
    pub remaining_quota: Option<u64>,
    /// 总配额，单位：vCPU核心数
    pub total_quota: Option<u64>,
    /// 可用区
    pub zone: Option<String>,
}

/// `StartInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15735>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StartInstancesRequest {
    /// 一个或多个待操作的实例ID。可通过[DescribeInstances](https://cloud.tencent.com/document/api/213/15728)接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `StopInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15743>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StopInstancesRequest {
    /// 一个或多个待操作的实例ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 实例的关闭模式。取值范围： SOFT_FIRST：表示在正常关闭失败后进行强制关闭 HARD：直接强制关闭 SOFT：仅软关机 默认取值：SOFT。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stop_type: Option<String>,
    /// 按量计费实例关机收费模式。 取值范围： KEEP_CHARGING：关机继续收费 STOP_CHARGING：关机停止收费 默认取值：KEEP_CHARGING。
    /// 该参数只针对部分按量计费实例生效，详情参考[按量计费实例关机不收费说明](https://cloud.tencent.com/document/product/213/19918)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub stopped_mode: Option<String>,
}

/// `TerminateInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/15723>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TerminateInstancesRequest {
    /// 一个或多个待操作的实例ID。可通过 DescribeInstances 接口返回值中的 InstanceId 获取。每次请求批量实例的上限为100。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 释放弹性IP。EIP2.0下，仅提供主网卡下首个EIP，EIP类型限定在HighQualityEIP、AntiDDoSEIP、EIPv6、HighQualityEIPv6这几种类型。默认行为不释放。
    /// 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub release_address: Option<bool>,
    /// 释放实例挂载的包年包月数据盘。true表示销毁实例同时释放包年包月数据盘，false表示只销毁实例。 默认值：false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub release_prepaid_data_disks: Option<bool>,
}

/// `TerminateResourcePoolPacksRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/129949>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TerminateResourcePoolPacksRequest {
    /// 实例资源池ID列表，支持批量销毁。形如：rpp-6rk3550n。每次请求的实例的上限为100。
    #[builder(into)]
    pub dedicated_resource_pack_ids: Vec<String>,
}
