//! 实例管理接口的请求与响应。
//!
//! 创建、变配、询价与列表查询见 `instance_purchase.rs`，嵌套类型见 `instance_types.rs`。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{ClusterTopology, TagInfo};
use super::instance_types::{
    AddressInfo, AutoStrategy, BackupConfig, CdbZoneDataResult, CheckMigrateResult,
    ClusterNodeInfo, DBSwitchInfo, DeployGroupInfo, HistoryJob, InstEventInfo,
    InstanceChargePrepaid, InstanceRebootTime, MigrateClusterRoInfo, NodeDistribution,
    PeriodStrategy, ReleaseResult, RoGroup, RoGroupAttr, RoWeightValue, SlaveConfig,
    TagsInfoOfInstance, TimeIntervalStrategy,
};

/// `StartCpuExpand` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/96017>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StartCpuExpandRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 扩容类型，支持自动扩容和自定义扩容。
    ///
    /// - `auto`：自动扩容
    /// - `manual`：自定义扩容，扩容时间为立即生效
    /// - `timeInterval`：自定义扩容，扩容时间为按时间段
    /// - `period`：自定义扩容，扩容时间为按周期
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 自定义扩容时，扩容的 CPU 核心数。类型为 `manual`、`timeInterval`、`period` 时必传。
    ///
    /// 扩容的 CPU 核心数上限为当前实例 CPU 核心数，比如 8 核 16G 最大可手动扩容的 CPU 核心数为 8，
    /// 即范围为 1 - 8。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expand_cpu: Option<u64>,
    /// 自动扩容策略。类型为 `auto` 时必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_strategy: Option<AutoStrategy>,
    /// 按时间段扩容策略。类型为 `timeInterval` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_interval_strategy: Option<TimeIntervalStrategy>,
    /// 按周期扩容策略。类型为 `period` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub period_strategy: Option<PeriodStrategy>,
}

/// `StartCpuExpand` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/96017>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StartCpuExpandResponse {
    /// 异步任务 ID。可以调用 `DescribeAsyncRequestInfo` 传入该 ID，进行任务执行进度的查询。
    pub async_request_id: Option<String>,
}

/// `DescribeCPUExpandStrategyInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/116999>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCPUExpandStrategyInfoRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeCPUExpandStrategyInfo` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/116999>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCPUExpandStrategyInfoResponse {
    /// 策略类型。为空说明尚未开通弹性扩容策略。
    ///
    /// - `auto`：自动扩容
    /// - `manual`：自定义扩容，扩容时间为立即生效
    /// - `timeInterval`：自定义扩容，扩容时间为按时间段
    /// - `period`：自定义扩容，扩容时间为按周期
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    /// 自定义扩容，且扩容时间为立即生效时的 CPU。类型为 `manual` 时有效。
    pub expand_cpu: Option<u64>,
    /// 自动扩容策略。类型为 `auto` 时有效。
    pub auto_strategy: Option<AutoStrategy>,
    /// 按周期扩容策略。类型为 `period` 时有效。
    pub period_strategy: Option<PeriodStrategy>,
    /// 按时间段扩容策略。类型为 `timeInterval` 时有效。
    pub time_interval_strategy: Option<TimeIntervalStrategy>,
}

/// `DescribeCpuExpandHistory` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/118750>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCpuExpandHistoryRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 扩容策略，值包括：`all`、`manual`、`auto`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expand_strategy: Option<String>,
    /// 扩容状态，值包括：`all`、`extend`、`reduce`、`extend_failed`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 查询的开始时间，秒级时间戳。只能查看 30 天内的扩容历史。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<u64>,
    /// 查询的结束时间，秒级时间戳，默认为当前时间。只能查看 30 天内的扩容历史。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<u64>,
    /// 分页偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页大小，默认 `20`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeCpuExpandHistory` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/118750>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCpuExpandHistoryResponse {
    /// 满足查询要求的扩容历史。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<HistoryJob>,
    /// 总数。
    pub total_count: Option<u64>,
}

/// `StopCpuExpand` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/96016>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StopCpuExpandRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `StopCpuExpand` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/96016>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StopCpuExpandResponse {
    /// 异步任务 ID。在调用 `DescribeAsyncRequestInfo` 进行任务执行进度的查询时，可以传入该 ID。
    pub async_request_id: Option<String>,
}

/// `CreateDeployGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/38681>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDeployGroupRequest {
    /// 置放群组名称，最长不能超过 60 个字符。
    #[builder(into)]
    pub deploy_group_name: String,
    /// 置放群组描述，最长不能超过 200 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 置放群组的亲和性策略，目前仅支持取值为 `1`，策略 1 表示同台物理机上限制实例的个数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub affinity: Option<Vec<u64>>,
    /// 置放群组亲和性策略 1 中同台物理机上实例的限制个数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit_num: Option<u64>,
    /// 置放群组机型属性，可选参数：`SH12+SH02`、`TS85`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dev_class: Option<Vec<String>>,
}

/// `CreateDeployGroup` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/38681>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDeployGroupResponse {
    /// 置放群组 ID。
    pub deploy_group_id: Option<String>,
}

/// `DescribeDeployGroupList` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/38679>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDeployGroupListRequest {
    /// 置放群组 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_group_id: Option<String>,
    /// 置放群组名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_group_name: Option<String>,
    /// 返回数量，默认为 `20`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 偏移量，默认为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeDeployGroupList` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/38679>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDeployGroupListResponse {
    /// 符合条件的记录总数。
    pub total: Option<u64>,
    /// 返回列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<DeployGroupInfo>,
}

/// `ModifyNameOrDescByDpId` 请求参数
///
/// 置放群组名和置放群组描述不能都为空。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/38678>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyNameOrDescByDpIdRequest {
    /// 置放群组 ID。
    #[builder(into)]
    pub deploy_group_id: String,
    /// 置放群组名称，最长不能超过 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_group_name: Option<String>,
    /// 置放群组描述，最长不能超过 200 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
}

/// `DeleteDeployGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/38680>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDeployGroupsRequest {
    /// 要删除的置放群组 ID 列表。
    #[builder(into)]
    pub deploy_group_ids: Vec<String>,
}

/// `AddTimeWindow` 请求参数
///
/// 一周中应至少设置一天的时间窗。每一个时间段的格式形如：`10:00-12:00`；起始时间按半个小时对齐；
/// 最短半个小时，最长三个小时；可设置多个时间段。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/33891>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AddTimeWindowRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 星期一的可维护时间段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub monday: Option<Vec<String>>,
    /// 星期二的可维护时间窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tuesday: Option<Vec<String>>,
    /// 星期三的可维护时间窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub wednesday: Option<Vec<String>>,
    /// 星期四的可维护时间窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub thursday: Option<Vec<String>>,
    /// 星期五的可维护时间窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub friday: Option<Vec<String>>,
    /// 星期六的可维护时间窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub saturday: Option<Vec<String>>,
    /// 星期日的可维护时间窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sunday: Option<Vec<String>>,
    /// 最大延迟阈值（秒），仅对主实例和灾备实例有效。默认值：`10`，取值范围：1-10 的整数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_delay_time: Option<u64>,
}

/// `DescribeTimeWindow` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/33889>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTimeWindowRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeTimeWindow` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/33889>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTimeWindowResponse {
    /// 星期一的可维护时间列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub monday: Vec<String>,
    /// 星期二的可维护时间列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tuesday: Vec<String>,
    /// 星期三的可维护时间列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub wednesday: Vec<String>,
    /// 星期四的可维护时间列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub thursday: Vec<String>,
    /// 星期五的可维护时间列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub friday: Vec<String>,
    /// 星期六的可维护时间列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub saturday: Vec<String>,
    /// 星期日的可维护时间列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sunday: Vec<String>,
    /// 最大数据延迟阈值。
    pub max_delay_time: Option<u64>,
}

/// `ModifyTimeWindow` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/33888>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyTimeWindowRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 修改后的可维护时间段，其中每一个时间段的格式形如：`10:00-12:00`。
    ///
    /// 起止时间按半个小时对齐；最短半个小时，最长三个小时；最多设置两个时间段；
    /// 起止时间范围为：`[00:00, 24:00]`。
    #[builder(into)]
    pub time_ranges: Vec<String>,
    /// 指定修改哪一天的可维护时间段。如果不指定该值或者为空，则默认一周七天都修改。
    ///
    /// 可能的取值为：`monday`、`tuesday`、`wednesday`、`thursday`、`friday`、`saturday`、`sunday`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weekdays: Option<Vec<String>>,
    /// 数据延迟阈值（秒），仅对主实例和灾备实例有效。
    ///
    /// 不传默认不修改，保持原来的阈值，取值范围：1-10 的整数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_delay_time: Option<u64>,
}

/// `DeleteTimeWindow` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/33890>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteTimeWindowRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `BalanceRoGroupLoad` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/40940>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct BalanceRoGroupLoadRequest {
    /// RO 组的 ID，格式如：`cdbrg-c1nl9rpv`。可通过 `DescribeRoGroups` 获取。
    #[builder(into)]
    pub ro_group_id: String,
}

/// `DescribeDBInstanceConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17491>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBInstanceConfigRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeDBInstanceConfig` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17491>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBInstanceConfigResponse {
    /// 主实例数据保护方式。
    ///
    /// 可能的返回值：`0` - 异步复制方式，`1` - 半同步复制方式，`2` - 强同步复制方式。
    pub protect_mode: Option<u64>,
    /// 主实例部署方式，可能的返回值：`0` - 单可用区部署，`1` - 多可用区部署。
    pub deploy_mode: Option<u64>,
    /// 实例主可用区信息，格式如 `ap-shanghai-2`。
    pub zone: Option<String>,
    /// 双节点、三节点、四节点实例第一备库的配置信息。
    ///
    /// 查询双节点时，此参数返回为双节点的备库信息；查询三节点、四节点时，返回为实例的第一备库信息。
    pub slave_config: Option<SlaveConfig>,
    /// 三节点、四节点实例第二备库的配置信息。
    pub backup_config: Option<BackupConfig>,
    /// 是否切换备库。
    pub switched: Option<bool>,
    /// 四节点实例第三备库的配置信息。
    pub fourth_config: Option<BackupConfig>,
}

/// `CloseWanService` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15863>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloseWanServiceRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    /// 可传入只读组 ID 关闭只读组外网访问。
    #[builder(into)]
    pub instance_id: String,
    /// 变更云盘版实例只读组时，`instance_id` 传实例 ID，需要额外指定该参数表示操作只读组。
    ///
    /// 如果操作读写节点则不需指定该参数。示例值：`cdb-xxx/readonly`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub op_resource_id: Option<String>,
}

/// `CloseWanService` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15863>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloseWanServiceResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `CreateRoInstanceIp` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/46596>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRoInstanceIpRequest {
    /// 只读实例 ID，格式如：`cdbro-3i70uj0k`，与云数据库控制台页面中显示的只读实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 子网描述符，例如：`subnet-1typ0s7d`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_subnet_id: Option<String>,
    /// vpc 描述符，例如：`vpc-a23yt67j`。如果传了该字段则 `uniq_subnet_id` 必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_vpc_id: Option<String>,
}

/// `CreateRoInstanceIp` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/46596>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRoInstanceIpResponse {
    /// 只读实例的私有网络的 ID。
    pub ro_vpc_id: Option<i64>,
    /// 只读实例的子网 ID。
    pub ro_subnet_id: Option<i64>,
    /// 只读实例的内网 IP 地址。
    pub ro_vip: Option<String>,
    /// 只读实例的内网端口号。
    pub ro_vport: Option<u64>,
}

/// `DescribeCdbZoneConfig` 请求参数
///
/// 官方接口无业务入参。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/80281>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCdbZoneConfigRequest {}

/// `DescribeCdbZoneConfig` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/80281>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCdbZoneConfigResponse {
    /// 售卖规格和地域信息集合。
    pub data_result: Option<CdbZoneDataResult>,
}

/// `DescribeDBFeatures` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/85925>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBFeaturesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeDBFeatures` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/85925>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBFeaturesResponse {
    /// 是否支持数据库审计功能。
    pub is_support_audit: Option<bool>,
    /// 开启审计是否需要升级内核版本。
    pub audit_need_upgrade: Option<bool>,
    /// 是否支持数据库加密功能。
    pub is_support_encryption: Option<bool>,
    /// 开启加密是否需要升级内核版本。
    pub encryption_need_upgrade: Option<bool>,
    /// 是否为异地只读实例。
    pub is_remote_ro: Option<bool>,
    /// 主实例所在地域。
    ///
    /// 此参数可能返回空值，可忽略。如需获取实例所在地域详情，可调用 `DescribeDBInstances` 接口查询。
    pub master_region: Option<String>,
    /// 是否支持小版本升级。
    pub is_support_update_sub_version: Option<bool>,
    /// 当前内核版本。
    pub current_sub_version: Option<String>,
    /// 可供升级的内核版本。
    pub target_sub_version: Option<String>,
    /// 单点故障时是否自动从半同步降级成异步。
    pub semi_sync_auto: Option<bool>,
}

/// `DescribeDBInstanceCharset` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15866>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBInstanceCharsetRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeDBInstanceCharset` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15866>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBInstanceCharsetResponse {
    /// 实例的默认字符集，如 `latin1`、`utf8` 等。
    pub charset: Option<String>,
}

/// `DescribeDBInstanceGTID` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15862>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBInstanceGTIDRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeDBInstanceGTID` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15862>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBInstanceGTIDResponse {
    /// GTID 是否开通的标记，可能的取值为：`0` - 未开通，`1` - 已开通。
    #[serde(rename = "IsGTIDOpen")]
    pub is_gtid_open: Option<i64>,
}

/// `DescribeDBInstanceInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/44160>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBInstanceInfoRequest {
    /// 实例 ID，仅支持输入主实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeDBInstanceInfo` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/44160>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBInstanceInfoResponse {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 是否开通加密，`YES` 已开通，`NO` 未开通。
    pub encryption: Option<String>,
    /// 加密使用的密钥 ID。
    pub key_id: Option<String>,
    /// 密钥所在地域。
    pub key_region: Option<String>,
    /// 当前 CDB 后端服务使用的 KMS 服务的默认地域。
    pub default_kms_region: Option<String>,
}

/// `DescribeDBInstanceRebootTime` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15874>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBInstanceRebootTimeRequest {
    /// 实例的 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    /// 可输入多个实例 ID 进行查询。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `DescribeDBInstanceRebootTime` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15874>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBInstanceRebootTimeResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 返回的参数信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<InstanceRebootTime>,
}

/// `DescribeDBSwitchRecords` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17490>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBSwitchRecordsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 分页偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页大小，默认值为 `50`，最小值为 `1`，最大值为 `1000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeDBSwitchRecords` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17490>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBSwitchRecordsResponse {
    /// 实例切换记录的总数。
    pub total_count: Option<u64>,
    /// 实例切换记录详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<DBSwitchInfo>,
}

/// `DescribeInstanceUpgradeType` 请求参数
///
/// 规格与可用区 ID 的有效值请使用 `DescribeCdbZoneConfig` 获取。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/107630>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceUpgradeTypeRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 目标实例 CPU 的核数。
    pub dst_cpu: f64,
    /// 目标实例内存大小，单位：MB。
    pub dst_memory: u64,
    /// 目标实例磁盘大小，单位：GB。
    pub dst_disk: u64,
    /// 目标实例数据库版本。可选值：`5.6`、`5.7`、`8.0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_version: Option<String>,
    /// 目标实例部署模型，默认为 `0`。`0` - 表示单可用区，`1` - 表示多可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_deploy_mode: Option<u64>,
    /// 目标实例复制类型。`0` - 表示异步复制，`1` - 表示半同步复制，`2` - 表示强同步复制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_protect_mode: Option<u64>,
    /// 目标实例备机 1 可用区 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_slave_zone: Option<i64>,
    /// 目标实例备机 2 可用区 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_backup_zone: Option<i64>,
    /// 目标实例类型。
    ///
    /// 支持值包括：`CUSTOM` - 通用型实例，`EXCLUSIVE` - 独享型实例，`ONTKE` - ONTKE 单节点实例，
    /// `CLOUD_NATIVE_CLUSTER` - 云盘版标准型，`CLOUD_NATIVE_CLUSTER_EXCLUSIVE` - 云盘版加强型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_cdb_type: Option<String>,
    /// 目标实例主可用区 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_zone_id: Option<i64>,
    /// 独享集群 CDB 实例的节点分布情况。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_distribution: Option<NodeDistribution>,
    /// 云盘版的节点拓扑配置。节点 ID 信息可通过 `DescribeClusterInfo` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_topology: Option<ClusterTopology>,
    /// 目标实例备机 3 可用区 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_fourth_zone: Option<i64>,
}

/// `DescribeInstanceUpgradeType` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/107630>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceUpgradeTypeResponse {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 实例升级类型。`Trsf` - 迁移升级，`InPlace` - 原地升级，`Topology` - 架构升级。
    pub upgrade_type: Option<String>,
}

/// `DescribeRoGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/40939>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRoGroupsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeRoGroups` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/40939>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRoGroupsResponse {
    /// RO 组信息数组，一个实例可关联多个 RO 组。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ro_groups: Vec<RoGroup>,
}

/// `DescribeRoMinScale` 请求参数
///
/// `ro_instance_id` 与 `master_instance_id` 不能同时为空。当传入参数包含 `ro_instance_id` 时，
/// 返回值为只读实例升级时的最小规格；当只包含 `master_instance_id` 时，返回值为只读实例购买时的最小规格。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/46009>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRoMinScaleRequest {
    /// 只读实例 ID，格式如：`cdbro-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_instance_id: Option<String>,
    /// 主实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub master_instance_id: Option<String>,
}

/// `DescribeRoMinScale` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/46009>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRoMinScaleResponse {
    /// 内存规格大小，单位为：MB。
    pub memory: Option<u64>,
    /// 磁盘规格大小，单位为：GB。
    pub volume: Option<u64>,
}

/// `DescribeTagsOfInstanceIds` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32666>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTagsOfInstanceIdsRequest {
    /// 实例列表。实例 ID 可通过 `DescribeDBInstances` 接口获取。可传入的数组长度暂无限制。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 分页偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页大小。默认为 `15`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeTagsOfInstanceIds` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32666>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTagsOfInstanceIdsResponse {
    /// 分页偏移量。
    pub offset: Option<u64>,
    /// 分页大小。
    pub limit: Option<u64>,
    /// 实例标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rows: Vec<TagsInfoOfInstance>,
}

/// `IsolateDBInstance` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15869>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct IsolateDBInstanceRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `ModifyAutoRenewFlag` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/19652>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAutoRenewFlagRequest {
    /// 实例的 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    /// 可输入多个实例 ID 进行修改。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 自动续费标记，可取值的有：`0` - 不自动续费，`1` - 自动续费。
    pub auto_renew: u64,
}

/// `ModifyDBInstanceModes` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/123856>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDBInstanceModesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 云数据库的模式，目前仅支持传入 `protectMode` 表示修改主从同步方式。
    #[builder(into)]
    pub mode: String,
    /// 数据同步方式，可选值：`0` - 异步复制，`1` - 半同步复制，`2` - 强同步复制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protect_mode: Option<u64>,
    /// 支持半同步自定义降级。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub semi_sync_auto_degrade: Option<bool>,
}

/// `ModifyDBInstanceModes` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/123856>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyDBInstanceModesResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `ModifyDBInstanceName` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15877>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDBInstanceNameRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 修改后的实例名称，长度不能超过 60。
    ///
    /// 仅支持数字、英文大小写字母、中文以及特殊字符 `-_./()[]（）+=:：@`。
    #[builder(into)]
    pub instance_name: String,
}

/// `ModifyDBInstanceProject` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15868>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDBInstanceProjectRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    /// 可输入多个实例 ID 进行修改。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 实例所属项目的 ID，可在账号中心下的项目管理页面查询。
    ///
    /// 官方参数表标注为非必选，但描述中说明“此项为必填”，调用时请务必传入。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub new_project_id: Option<i64>,
}

/// `ModifyDBInstanceReadOnlyStatus` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/112485>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDBInstanceReadOnlyStatusRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    /// 此接口不支持设置云盘版实例为只读。
    #[builder(into)]
    pub instance_id: String,
    /// 是否设置为只读。`1` 表示设置实例为只读，`0` 表示解除只读状态。
    pub read_only: u64,
}

/// `ModifyDBInstanceVipVport` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15867>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDBInstanceVipVportRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c2nl9rpv` 或者 `cdbrg-c3nl9rpv`，
    /// 可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 目标 IP。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_ip: Option<String>,
    /// 目标端口，支持范围为：`[1024-65535]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_port: Option<u64>,
    /// 私有网络统一 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_vpc_id: Option<String>,
    /// 子网统一 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_subnet_id: Option<String>,
    /// 进行基础网络转 VPC 网络和 VPC 网络下的子网变更时，原网络中旧 IP 的回收时间。
    ///
    /// 单位为小时，取值范围为 0-168，默认值为 `24` 小时。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub release_duration: Option<u64>,
    /// 变更集群版实例只读组时，`instance_id` 传实例 ID，需要额外指定该参数表示操作只读组。
    ///
    /// 如果操作读写节点则不需指定该参数。示例值：`cdb-xxx/readonly`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub op_resource_id: Option<String>,
}

/// `ModifyInstanceTag` 请求参数
///
/// `replace_tags` 和 `delete_tags` 必填一个。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32664>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstanceTagRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 要增加或修改的标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub replace_tags: Option<Vec<TagInfo>>,
    /// 要删除的标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_tags: Option<Vec<TagInfo>>,
}

/// `ModifyProtectMode` 请求参数
///
/// 官方说明：仅专属集群可调用，该接口即将下线。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/113922>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyProtectModeRequest {
    /// 数据复制方式。`0` - 表示异步复制，`1` - 表示半同步复制，`2` - 表示强同步复制。
    pub protect_mode: u64,
    /// 实例 ID。
    #[builder(into)]
    pub instance_id: String,
}

/// `ModifyRoGroupInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/40938>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRoGroupInfoRequest {
    /// RO 组的 ID。可通过 `DescribeRoGroups` 接口获取。
    #[builder(into)]
    pub ro_group_id: String,
    /// RO 组的详细信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_info: Option<RoGroupAttr>,
    /// RO 组内实例的权重。
    ///
    /// 若修改 RO 组的权重模式为用户自定义模式（`custom`），则必须设置该参数，
    /// 且需要设置每个 RO 实例的权重值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_weight_values: Option<Vec<RoWeightValue>>,
    /// 是否重新均衡 RO 组内的 RO 实例的负载，默认值为 `0`。
    ///
    /// 支持值包括：`1` - 重新均衡负载；`0` - 不重新均衡负载。设置为重新均衡负载时，
    /// RO 组内 RO 实例会有一次数据库连接瞬断，请确保应用程序能重连数据库。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_balance_ro_load: Option<u64>,
}

/// `ModifyRoGroupInfo` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/40938>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyRoGroupInfoResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `ModifyRoGroupVipVport` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/121628>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRoGroupVipVportRequest {
    /// RO 组的 ID。
    #[builder(into)]
    pub u_group_id: String,
    /// 目标 IP。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_ip: Option<String>,
    /// 目标端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_port: Option<u64>,
}

/// `OfflineIsolatedInstances` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/36197>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OfflineIsolatedInstancesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `OpenDBInstanceEncryption` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/86608>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OpenDBInstanceEncryptionRequest {
    /// 云数据库实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 用户自定义密钥 ID，CMK 唯一标识符。该值为空时，将使用腾讯云自动生成的密钥 `KMS-CDB`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_id: Option<String>,
    /// 用户自定义密钥的存储地域。如：`ap-guangzhou`。`key_id` 不为空时，该参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_region: Option<String>,
}

/// `OpenDBInstanceGTID` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17489>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OpenDBInstanceGTIDRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `OpenDBInstanceGTID` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17489>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OpenDBInstanceGTIDResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `OpenWanService` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15875>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OpenWanServiceRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。可以传入只读组 ID。
    #[builder(into)]
    pub instance_id: String,
    /// 变更集群版实例只读组时，`instance_id` 传实例 ID，需要额外指定该参数表示操作只读组。
    ///
    /// 如果操作读写节点则不需指定该参数。示例值：`cdb-xxx/readonly`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub op_resource_id: Option<String>,
}

/// `OpenWanService` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15875>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OpenWanServiceResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `ReleaseIsolatedDBInstances` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/40937>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReleaseIsolatedDBInstancesRequest {
    /// 实例 ID，单个实例 ID 格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    /// 可输入多个实例 ID 进行操作。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `ReleaseIsolatedDBInstances` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/40937>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReleaseIsolatedDBInstancesResponse {
    /// 解隔离操作的结果集。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<ReleaseResult>,
}

/// `RenewDBInstance` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/30160>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RenewDBInstanceRequest {
    /// 待续费的实例 ID，格式如：`cdb-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 续费时长，单位：月，可选值包括 `[1,2,3,4,5,6,7,8,9,10,11,12,24,36]`。
    pub time_span: u64,
    /// 如果需要将按量计费实例续费为包年包月的实例，该入参的值需要指定为 `PREPAID`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub modify_pay_type: Option<String>,
    /// 自动续费标记，`0` 表示不自动续费，`1` 表示进行自动续费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_renew: Option<u64>,
}

/// `RenewDBInstance` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/30160>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RenewDBInstanceResponse {
    /// 订单 ID。
    pub deal_id: Option<String>,
}

/// `RestartDBInstances` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17488>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RestartDBInstancesRequest {
    /// 实例 ID 数组，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `RestartDBInstances` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/17488>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RestartDBInstancesResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `StartReplication` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/66849>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StartReplicationRequest {
    /// 实例 ID。仅支持只读实例。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `StartReplication` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/66849>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StartReplicationResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `StopReplication` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/66848>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StopReplicationRequest {
    /// 实例 ID。仅支持只读实例。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `StopReplication` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/66848>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StopReplicationResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `SwitchDBInstanceMasterSlave` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/52171>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SwitchDBInstanceMasterSlaveRequest {
    /// 实例 ID。
    #[builder(into)]
    pub instance_id: String,
    /// 目标从实例，默认值为 `first`。
    ///
    /// 可选值：`first` - 第一备机；`second` - 第二备机；`third` - 第三备机。
    /// 仅多可用区实例支持设置为 `second`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_slave: Option<String>,
    /// 是否时间窗内切换。默认为 `false`，即不在时间窗内切换。
    ///
    /// 官方说明：如果设置了 `ForceSwitch` 参数为 `True`，则该参数不生效
    /// （当前官方参数表未列出 `ForceSwitch`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub wait_switch: Option<bool>,
    /// 集群版实例指定节点 ID 发起主从切换。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dst_node_id: Option<String>,
    /// 等待主备位点差收敛到阈值以内的最长时间，范围：30s-3600s。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sync_timeout: Option<u64>,
    /// slave 执行位点和读到位点差值，在最长等待时间内，位点差需小于该值才启动切换。
    ///
    /// 官方类型为字符串，示例值：`1048576`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sync_distance: Option<String>,
}

/// `SwitchDBInstanceMasterSlave` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/52171>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SwitchDBInstanceMasterSlaveResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `SwitchDrInstanceToMaster` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/52562>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SwitchDrInstanceToMasterRequest {
    /// 灾备实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 忽略同步延迟的阈值，不填默认为 `0`，表示完全等待追平。取值范围：`[0, 104857600]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ignore_sync_delay: Option<u64>,
}

/// `SwitchDrInstanceToMaster` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/52562>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SwitchDrInstanceToMasterResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `SwitchForUpgrade` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15864>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SwitchForUpgradeRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 是否开启关联切换，`true` 为开启，`false` 为关闭，默认 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_related_switch: Option<bool>,
}

/// `DescribeInstanceUpgradeCheckJob` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/110469>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceUpgradeCheckJobRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 目标数据库版本，可选值：`5.6`、`5.7`、`8.0`。不支持跨版本升级，升级后不支持版本降级。
    #[builder(into)]
    pub dst_mysql_version: String,
}

/// `DescribeInstanceUpgradeCheckJob` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/110469>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceUpgradeCheckJobResponse {
    /// 24 小时内是否存在历史升级校验任务。
    pub exist_upgrade_check_job: Option<bool>,
    /// 任务 ID。
    pub job_id: Option<i64>,
}

/// `SubmitInstanceUpgradeCheckJob` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/110468>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SubmitInstanceUpgradeCheckJobRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 目标数据库版本，可选值：`5.6`、`5.7`、`8.0`。不支持跨版本升级，升级后不支持版本降级。
    #[builder(into)]
    pub dst_mysql_version: String,
}

/// `SubmitInstanceUpgradeCheckJob` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/110468>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubmitInstanceUpgradeCheckJobResponse {
    /// 任务 ID。
    pub job_id: Option<i64>,
}

/// `CheckMigrateCluster` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105117>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckMigrateClusterRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 实例 CPU 核数。当 `instance_id` 为主实例时必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu: Option<u64>,
    /// 实例内存大小，单位：MB。当 `instance_id` 为主实例时必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub memory: Option<u64>,
    /// 实例硬盘大小，单位：GB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub volume: Option<u64>,
    /// 磁盘类型。`CLOUD_SSD`：SSD 云硬盘；`CLOUD_HSSD`：增强型 SSD 云硬盘。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_type: Option<String>,
    /// 云盘版节点拓扑配置。当 `instance_id` 为主实例时必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_topology: Option<ClusterTopology>,
    /// 迁移实例类型。
    ///
    /// 支持值包括：`CLOUD_NATIVE_CLUSTER` - 标准型云盘版实例，
    /// `CLOUD_NATIVE_CLUSTER_EXCLUSIVE` - 加强型云盘版实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 只读实例信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_info: Option<Vec<MigrateClusterRoInfo>>,
}

/// `CheckMigrateCluster` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105117>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckMigrateClusterResponse {
    /// 校验是否通过，通过为 `pass`，失败为 `fail`。
    pub check_result: Option<String>,
    /// 校验项。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<CheckMigrateResult>,
}

/// `DescribeClusterInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105116>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterInfoRequest {
    /// 实例 ID，仅能输入实例架构为云盘版的实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeClusterInfo` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105116>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterInfoResponse {
    /// 实例名称。
    pub cluster_name: Option<String>,
    /// 云盘版实例的读写地址信息。
    pub read_write_address: Option<AddressInfo>,
    /// 云盘版实例的只读地址信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub read_only_address: Vec<AddressInfo>,
    /// 云盘版实例的节点列表信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub node_list: Vec<ClusterNodeInfo>,
    /// 只读空间保护阈值，单位 GB。
    pub readonly_limit: Option<u64>,
    /// 实例节点数。
    pub node_count: Option<u64>,
}

/// `DescribeInstanceAlarmEvents` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/103572>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeInstanceAlarmEventsRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 事件查询范围开始时间，闭区间。示例值：`2024-01-15 00:00:00`
    #[builder(into)]
    pub start_time: String,
    /// 事件查询范围截止时间，闭区间。示例值：`2024-01-30 00:00:00`
    #[builder(into)]
    pub end_time: String,
    /// 事件名称。
    ///
    /// 有状态事件：`Outofmemory` - 内存 OOM；`Switch` - 主从切换；`Roremove` - 只读实例剔除；
    /// `MemoryUsedHigh` - 内存使用率过高；`Restart` - 实例重启；`ServerFailureNodeMigration`。
    ///
    /// 无状态事件：`CPUExpansion` - CPU 性能扩容；`CPUExpansionFailed` - CPU 性能扩容失败；
    /// `CPUContraction` - CPU 性能回缩；`PlannedSwitch` - 计划内主备切换；
    /// `OverusedReadonlySet` - 实例将被锁定；`OverusedReadWriteSet` - 实例解除锁定。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub event_name: Option<Vec<String>>,
    /// 事件状态。`1` - 发生事件；`0` - 恢复事件；`-` - 无状态事件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub event_status: Option<String>,
    /// 排序方式。按事件发生时间进行排序，`DESC` - 倒排；`ASC` - 正序，默认倒排。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order: Option<String>,
    /// 事件展示数量，默认为 `100`，最大为 `200`。官方类型为字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<String>,
    /// 偏移量。官方类型为字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<String>,
    /// 节点 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_id: Option<String>,
}

/// `DescribeInstanceAlarmEvents` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/103572>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeInstanceAlarmEventsResponse {
    /// 事件数。
    pub total_count: Option<u64>,
    /// 事件信息。官方在查询不到信息时返回 `null`，此处解析为空列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<InstEventInfo>,
}

/// `UpgradeRoGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/135261>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpgradeRoGroupRequest {
    /// 实例 ID。
    #[builder(into)]
    pub instance_id: String,
    /// RO 组的 ID。
    #[builder(into)]
    pub uniq_ro_group_id: String,
}

/// `UpgradeRoGroup` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/135261>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeRoGroupResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `ModifyInstanceChargeType` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/135816>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyInstanceChargeTypeRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 修改后的计费类型。`PREPAID`：包年包月，`POSTPAID_BY_HOUR`：按量计费。
    #[builder(into)]
    pub instance_charge_type: String,
    /// 修改后包年包月相关参数设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
}

/// `ModifyInstanceChargeType` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/135816>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyInstanceChargeTypeResponse {
    /// 订单 ID。
    pub deal_name: Option<String>,
}
