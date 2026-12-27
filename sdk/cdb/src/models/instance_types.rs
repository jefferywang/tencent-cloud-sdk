//! 实例相关接口使用的嵌套数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{TagInfoItem, TagInfoUnit};

/// CPU 弹性扩容的自动扩容策略
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AutoStrategy {
    /// 自动扩容阈值，可选值 `40`、`50`、`60`、`70`、`80`、`90`。
    ///
    /// 代表 CPU 利用率达到对应百分比时后台进行自动扩容。
    pub expand_threshold: u64,
    /// 自动缩容阈值，可选值 `10`、`20`、`30`。
    ///
    /// 代表 CPU 利用率达到对应百分比时后台进行自动缩容。
    pub shrink_threshold: u64,
    /// 弹性扩容观测周期（秒级），可取值为：`15`、`30`、`45`、`60`、`180`、`300`、`600`、`900`、`1800`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expand_second_period: Option<u64>,
    /// 缩容观测周期（秒级），可取值为：`300`、`600`、`900`、`1800`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub shrink_second_period: Option<u64>,
}

/// 按时间段扩容策略
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TimeIntervalStrategy {
    /// 开始扩容时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<u64>,
    /// 结束扩容时间，秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<u64>,
}

/// 扩容的周期
///
/// 类型名保留官方大小写。各字段取值 `true` 表示选择当天扩容，`false` 表示不选择。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TImeCycle {
    /// 按周期扩容时，是否选择周一扩容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub monday: Option<bool>,
    /// 按周期扩容时，是否选择周二扩容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tuesday: Option<bool>,
    /// 按周期扩容时，是否选择周三扩容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub wednesday: Option<bool>,
    /// 按周期扩容时，是否选择周四扩容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub thursday: Option<bool>,
    /// 按周期扩容时，是否选择周五扩容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub friday: Option<bool>,
    /// 按周期扩容时，是否选择周六扩容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub saturday: Option<bool>,
    /// 按周期扩容时，是否选择周日扩容。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sunday: Option<bool>,
}

/// 时间段
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TimeInterval {
    /// 开始时间。示例值：`02:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 结束时间。示例值：`03:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
}

/// 按周期扩容策略中的所选择的周期
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PeriodStrategy {
    /// 扩容周期。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_cycle: Option<TImeCycle>,
    /// 时间间隔。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub time_interval: Option<TimeInterval>,
}

/// 单条扩容历史记录
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HistoryJob {
    /// 操作类型。示例值：`extend`、`reduce`、`extend_failed`
    pub operation_type: Option<String>,
    /// 扩容类型。示例值：`manual`、`auto`、`oss`
    pub expand_type: Option<String>,
    /// 扩容开始时间，unix 时间戳。
    pub start_time: Option<u64>,
    /// 扩容结束时间，unix 时间戳。
    pub end_time: Option<u64>,
    /// 扩容前核数。
    pub old_cpu: Option<u64>,
    /// 扩容后核数。
    pub new_cpu: Option<u64>,
    /// 增减的 CPU 数。
    #[serde(rename = "ExtendCPUNum")]
    pub extend_cpu_num: Option<i64>,
    /// `extend_failed` 操作上报的错误信息。
    pub error: Option<String>,
}

/// 置放群组信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployGroupInfo {
    /// 置放群组 ID。
    pub deploy_group_id: Option<String>,
    /// 置放群组名称。
    pub deploy_group_name: Option<String>,
    /// 创建时间。
    pub create_time: Option<String>,
    /// 置放群组实例配额，表示一个置放群组中可容纳的最大实例数目。
    pub quota: Option<u64>,
    /// 置放群组亲和性策略，目前仅支持策略 1，即在物理机维度打散实例的分布。
    pub affinity: Option<String>,
    /// 置放群组亲和性策略 1 中，同台物理机上同个置放群组实例的限制个数。
    pub limit_num: Option<u64>,
    /// 置放群组详细信息。
    pub description: Option<String>,
    /// 置放群组物理机型属性。
    pub dev_class: Option<String>,
}

/// 从库的配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SlaveConfig {
    /// 从库复制方式，可能的返回值：`aysnc` - 异步，`semisync` - 半同步（官方文档原文如此拼写）。
    pub replication_mode: Option<String>,
    /// 从库可用区的正式名称，如 `ap-shanghai-2`。
    pub zone: Option<String>,
}

/// 第二、第三备库的配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BackupConfig {
    /// 备库复制方式，可能的返回值：`async` - 异步，`semisync` - 半同步。
    pub replication_mode: Option<String>,
    /// 备库可用区的正式名称，如 `ap-shanghai-2`。
    pub zone: Option<String>,
    /// 备库内网 IP 地址。
    pub vip: Option<String>,
    /// 备库访问端口。
    pub vport: Option<u64>,
}

/// 多可用区信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ZoneConf {
    /// 可用区部署方式，可能的值为：`0` - 单可用区；`1` - 多可用区。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deploy_mode: Vec<u64>,
    /// 主实例所在的可用区。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub master_zone: Vec<String>,
    /// 实例为多可用区部署时，备库 1 所在的可用区。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub slave_zone: Vec<String>,
    /// 实例为多可用区部署时，备库 2 所在的可用区。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub backup_zone: Vec<String>,
}

/// 售卖实例类型
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CdbSellType {
    /// 售卖实例名称。
    ///
    /// - `Z3`：高可用类型，对应规格中的 `DeviceType` 包含 `UNIVERSAL`、`EXCLUSIVE`
    /// - `CVM`：基础版类型，对应规格中的 `DeviceType` 是 `BASIC`（已下线）
    /// - `TKE`：基础版 v2 类型，对应规格中的 `DeviceType` 是 `BASIC_V2`
    /// - `CLOUD_NATIVE_CLUSTER`：云盘版标准型
    /// - `CLOUD_NATIVE_CLUSTER_EXCLUSIVE`：云盘版加强型
    /// - `CLOUD_NATIVE_CLUSTER_ULTRA`：云盘版旗舰型
    /// - `CLOUD_NATIVE_SINGLE_NODE`：云盘版单节点
    /// - `ECONOMICAL`：经济型
    pub type_name: Option<String>,
    /// 引擎版本号。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub engine_version: Vec<String>,
    /// 售卖规格 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub config_ids: Vec<i64>,
}

/// 磁盘售卖类型
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiskTypeConfigItem {
    /// 磁盘对应的实例类型。仅支持单节点（云盘）和云盘版。
    pub device_type: Option<String>,
    /// 可以选择的磁盘类型列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_type: Vec<String>,
}

/// 可用区售卖配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CdbZoneSellConf {
    /// 可用区状态。可能的返回值为：`1` - 上线；`3` - 停售；`4` - 不展示。
    pub status: Option<i64>,
    /// 可用区中文名称。
    pub zone_name: Option<String>,
    /// 实例类型是否为自定义类型。
    pub is_custom: Option<bool>,
    /// 是否支持灾备。
    pub is_support_dr: Option<bool>,
    /// 是否支持私有网络。
    pub is_support_vpc: Option<bool>,
    /// 小时计费实例最大售卖数量。
    pub hour_instance_sale_max_num: Option<i64>,
    /// 是否为默认可用区。
    pub is_default_zone: Option<bool>,
    /// 是否为黑石区。
    pub is_bm: Option<bool>,
    /// 支持的付费类型。可能的返回值为：`0` - 包年包月；`1` - 小时计费；`2` - 后付费。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub pay_type: Vec<String>,
    /// 数据复制类型。`0` - 异步复制；`1` - 半同步复制；`2` - 强同步复制。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub protect_mode: Vec<String>,
    /// 可用区名称。示例值：`ap-guangzhou-3`
    pub zone: Option<String>,
    /// 多可用区信息。
    pub zone_conf: Option<ZoneConf>,
    /// 可支持的灾备可用区信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dr_zone: Vec<String>,
    /// 是否支持跨可用区只读。
    pub is_support_remote_ro: Option<bool>,
    /// 可支持的跨可用区只读区信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub remote_ro_zone: Vec<String>,
    /// 独享型可用区状态。可能的返回值为：`1` - 上线；`3` - 停售；`4` - 不展示。
    pub ex_cluster_status: Option<i64>,
    /// 独享型可支持的跨可用区只读区信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ex_cluster_remote_ro_zone: Vec<String>,
    /// 独享型多可用区信息。
    pub ex_cluster_zone_conf: Option<ZoneConf>,
    /// 售卖实例类型数组，其中 `config_ids` 的值与 `configs` 结构体中的 `id` 一一对应。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sell_type: Vec<CdbSellType>,
    /// 可用区 ID。
    pub zone_id: Option<i64>,
    /// 是否支持 IPv6。
    pub is_support_ipv6: Option<bool>,
    /// 可支持的售卖数据库引擎类型。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub engine_type: Vec<String>,
    /// 云盘版实例在当前可用区的售卖状态。可能的返回值为：`1` - 上线；`3` - 停售；`4` - 不展示。
    pub cloud_native_cluster_status: Option<i64>,
    /// 云盘版或者单节点基础型支持的磁盘类型。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_type_conf: Vec<DiskTypeConfigItem>,
}

/// 地域售卖配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CdbRegionSellConf {
    /// 地域中文名称。
    pub region_name: Option<String>,
    /// 所属大区。
    pub area: Option<String>,
    /// 是否为默认地域。
    pub is_default_region: Option<i64>,
    /// 地域名称。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 地域的可用区售卖配置。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub region_config: Vec<CdbZoneSellConf>,
}

/// 售卖配置详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CdbSellConfig {
    /// 内存大小，单位为 MB。
    pub memory: Option<u64>,
    /// CPU 核心数。
    pub cpu: Option<u64>,
    /// 磁盘最小规格，单位为 GB。
    pub volume_min: Option<u64>,
    /// 磁盘最大规格，单位为 GB。
    pub volume_max: Option<u64>,
    /// 磁盘步长，单位为 GB。
    pub volume_step: Option<u64>,
    /// 每秒 IO 数量。
    pub iops: Option<u64>,
    /// 应用场景描述。
    pub info: Option<String>,
    /// 状态值，`0` 表示该规格对外售卖。
    pub status: Option<i64>,
    /// 实例类型。
    ///
    /// 可能的取值范围有：`UNIVERSAL`（通用型）、`EXCLUSIVE`（独享型）、`BASIC`（基础型）、
    /// `BASIC_V2`（基础型 v2）。
    pub device_type: Option<String>,
    /// 引擎类型描述，可能的取值范围有：`Innodb`、`RocksDB`。
    pub engine_type: Option<String>,
    /// 售卖规格 ID。
    pub id: Option<i64>,
}

/// 各地域可售卖的规格配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CdbZoneDataResult {
    /// 售卖规格所有集合。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub configs: Vec<CdbSellConfig>,
    /// 售卖地域可用区集合。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub regions: Vec<CdbRegionSellConf>,
}

/// 实例预期重启时间
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceRebootTime {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`，与云数据库控制台页面中显示的实例 ID 相同。
    pub instance_id: Option<String>,
    /// 预期重启时间，单位：秒。
    pub time_in_seconds: Option<u64>,
}

/// 云数据库切换记录
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DBSwitchInfo {
    /// 切换时间，格式为：`2017-09-03 01:34:31`。
    pub switch_time: Option<String>,
    /// 切换类型。
    ///
    /// 可能的返回值为：`TRANSFER` - 数据迁移；`MASTER2SLAVE` - 主备切换；`RECOVERY` - 主从恢复。
    pub switch_type: Option<String>,
}

/// 独享集群 CDB 实例的节点分布情况
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct NodeDistribution {
    /// 主实例 Master 节点所在主机 ID 或者只读实例所在主机 ID。
    #[builder(into)]
    pub node: String,
    /// 主实例第一 Slave 节点所在主机 ID。
    #[builder(into)]
    pub slave_node_one: String,
    /// 主实例第二 Slave 节点所在主机 ID。
    #[builder(into)]
    pub slave_node_two: String,
}

/// RO 实例的详细信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RoInstanceInfo {
    /// RO 组对应的主实例的 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub master_instance_id: Option<String>,
    /// RO 实例在 RO 组内的状态，可能的值：`online` - 在线，`offline` - 下线。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_status: Option<String>,
    /// RO 实例在 RO 组内上一次下线的时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offline_time: Option<String>,
    /// RO 实例在 RO 组内的权重。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weight: Option<u64>,
    /// RO 实例所在区域名称，如 `ap-shanghai`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub region: Option<String>,
    /// RO 可用区的正式名称，如 `ap-shanghai-2`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// RO 实例 ID，格式如：`cdbro-c1nl9rpv`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// RO 实例状态，可能返回值：`0` - 创建中，`1` - 运行中，`3` - 异地 RO，`4` - 删除中。
    ///
    /// 仅在使用 `DescribeDBInstances` 查询主实例信息时，返回值中异地 RO 的状态恒等于 `3`，
    /// 其他场景下无此值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<i64>,
    /// 实例类型，可能返回值：`1` - 主实例，`2` - 灾备实例，`3` - 只读实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<u64>,
    /// RO 实例名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 按量计费状态，可能的取值：`1` - 正常，`2` - 欠费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hour_fee_status: Option<i64>,
    /// RO 实例任务状态。
    ///
    /// 可能返回值：`0` - 没有任务，`1` - 升级中，`2` - 数据导入中，`3` - 开放 Slave 中，
    /// `4` - 外网访问开通中，`5` - 批量操作执行中，`6` - 回档中，`7` - 外网访问关闭中，
    /// `8` - 密码修改中，`9` - 实例名修改中，`10` - 重启中，`12` - 自建迁移中，`13` - 删除库表中，
    /// `14` - 灾备实例创建同步中。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_status: Option<i64>,
    /// RO 实例内存大小，单位：MB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub memory: Option<u64>,
    /// RO 实例硬盘大小，单位：GB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub volume: Option<u64>,
    /// 每次查询数量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub qps: Option<u64>,
    /// RO 实例的内网 IP 地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vip: Option<String>,
    /// RO 实例访问端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vport: Option<u64>,
    /// RO 实例所在私有网络 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_id: Option<i64>,
    /// RO 实例所在私有网络子网 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_id: Option<i64>,
    /// RO 实例规格描述，目前可取值 `CUSTOM`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// RO 实例数据库引擎版本，可能返回值：`5.1`、`5.5`、`5.6`、`5.7`、`8.0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_version: Option<String>,
    /// RO 实例到期时间，时间格式：`yyyy-mm-dd hh:mm:ss`。
    ///
    /// 如实例为按量计费模式，则此字段值为 `0000-00-00 00:00:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deadline_time: Option<String>,
    /// RO 实例计费类型，可能返回值：`0` - 包年包月，`1` - 按量计费，`2` - 后付费月结。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pay_type: Option<u64>,
    /// RO 延迟复制状态。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub replication_status: Option<String>,
}

/// 只读组参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RoGroup {
    /// 只读组模式。
    ///
    /// 可选值为：`alone` - 系统自动分配只读组；`allinone` - 新建只读组；`join` - 使用现有只读组。
    #[builder(into)]
    pub ro_group_mode: String,
    /// 只读组 ID。
    ///
    /// 若此数据结构在购买实例操作中被使用，则当只读组模式选择 `join` 时，此项为必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_id: Option<String>,
    /// 只读组名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_name: Option<String>,
    /// 是否启用延迟超限剔除功能，可选值：`1` - 启用；`0` - 不启用。
    ///
    /// 启用该功能后，只读实例与主实例的延迟超过延迟阈值，只读实例将被隔离。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_offline_delay: Option<u64>,
    /// 延迟阈值。单位：秒。值范围：1-10000，整数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_max_delay_time: Option<u64>,
    /// 最少实例保留个数，若购买只读实例数量小于设置数量将不做剔除。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub min_ro_in_group: Option<u64>,
    /// 读写权重分配模式，可选值：`system` - 系统自动分配；`custom` - 自定义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weight_mode: Option<String>,
    /// 该字段已经废弃，无意义。
    ///
    /// 查看只读实例的权重，请查看 `ro_instances` 字段里的 `weight` 值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weight: Option<u64>,
    /// 只读组中的只读实例详情。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_instances: Option<Vec<RoInstanceInfo>>,
    /// 只读组的内网 IP。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vip: Option<String>,
    /// 只读组的内网端口号。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vport: Option<u64>,
    /// 私有网络 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_vpc_id: Option<String>,
    /// 子网 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_subnet_id: Option<String>,
    /// 只读组所在的地域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_region: Option<String>,
    /// 只读组所在的可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_zone: Option<String>,
    /// 延迟复制时间。单位：秒。值范围：1-259200，整数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delay_replication_time: Option<u64>,
    /// 只读组类型，默认值：`normal`。
    ///
    /// 枚举值：`normal`：普通 RO 组；`direct`：纯网络转发模式；`default`：默认 RO 组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_type: Option<String>,
}

/// RO 组的配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RoGroupAttr {
    /// RO 组名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_name: Option<String>,
    /// RO 实例最大延迟阈值。单位为秒，最小值为 1。范围：`[1,10000]`，整数。
    ///
    /// RO 组必须设置了开启实例延迟剔除策略，该值才有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_max_delay_time: Option<u64>,
    /// 是否开启实例延迟剔除。`1` - 开启；`0` - 不开启。
    ///
    /// 若设置开启实例延迟剔除，则必须设置延迟阈值（`ro_max_delay_time`）参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_offline_delay: Option<u64>,
    /// 最少保留实例数，默认值为 `1`。可设置为小于或等于该 RO 组下 RO 实例个数的任意值。
    ///
    /// 若设置值大于 RO 实例数量将不做剔除；若设置为 `0`，所有实例延迟超限都会被剔除。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub min_ro_in_group: Option<u64>,
    /// 权重模式。`system` - 系统自动分配；`custom` - 用户自定义设置。
    ///
    /// 若设置 `custom` 模式，则必须设置 RO 实例权重配置（`ro_weight_values`）参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weight_mode: Option<String>,
    /// 延迟复制时间。单位：秒，范围：1 - 259200 秒，不传此参数表示不开启实例延迟复制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub replication_delay_time: Option<u64>,
}

/// RO 实例的权重值
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RoWeightValue {
    /// RO 实例 ID。
    #[builder(into)]
    pub instance_id: String,
    /// 权重值。取值范围为 `[0, 100]`。
    pub weight: u64,
}

/// 实例的标签信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TagsInfoOfInstance {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<TagInfoUnit>,
}

/// 解隔离任务结果
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReleaseResult {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 实例解隔离操作的结果值。返回值为 `0` 表示成功。
    pub code: Option<i64>,
    /// 实例解隔离操作的错误信息。
    pub message: Option<String>,
}

/// 5.7 升级 8.0 指定参数的结构
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpgradeEngineVersionParams {
    /// 参数名称。示例值：`default_collation_for_utf8mb4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 参数值。示例值：`utf8mb4_0900_ai_ci`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
}

/// 实例参数信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ParamInfo {
    /// 参数名。
    #[builder(into)]
    pub name: String,
    /// 参数值。
    #[builder(into)]
    pub value: String,
}

/// 标签结构
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct Tag {
    /// 标签键。
    #[builder(into)]
    pub key: String,
    /// 标签值。
    #[builder(into)]
    pub value: String,
}

/// 只读 vip 信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RoVipInfo {
    /// 只读 vip 状态。
    pub ro_vip_status: Option<i64>,
    /// 只读 vip 的子网。
    pub ro_subnet_id: Option<i64>,
    /// 只读 vip 的私有网络。
    pub ro_vpc_id: Option<i64>,
    /// 只读 vip 的端口号。
    pub ro_vport: Option<u64>,
    /// 只读 vip。
    pub ro_vip: Option<String>,
}

/// 单台备机信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SlaveInstanceInfo {
    /// 端口号。
    pub vport: Option<u64>,
    /// 地域信息。
    pub region: Option<String>,
    /// 虚拟 IP 信息。
    pub vip: Option<String>,
    /// 可用区信息。
    pub zone: Option<String>,
}

/// 备机信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SlaveInfo {
    /// 第一备机信息。
    pub first: Option<SlaveInstanceInfo>,
    /// 第二备机信息。
    pub second: Option<SlaveInstanceInfo>,
    /// 第三备机信息。
    pub third: Option<SlaveInstanceInfo>,
}

/// 主实例信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MasterInfo {
    /// 地域信息。
    pub region: Option<String>,
    /// 地域 ID。
    pub region_id: Option<i64>,
    /// 可用区 ID。
    pub zone_id: Option<i64>,
    /// 可用区信息。
    pub zone: Option<String>,
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 实例长 ID。
    pub resource_id: Option<String>,
    /// 实例状态。
    pub status: Option<i64>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 实例类型。
    pub instance_type: Option<u64>,
    /// 任务状态。
    pub task_status: Option<i64>,
    /// 内存容量。
    pub memory: Option<u64>,
    /// 硬盘容量。
    pub volume: Option<u64>,
    /// 实例机型。
    pub device_type: Option<String>,
    /// 每秒查询数。
    pub qps: Option<u64>,
    /// 私有网络 ID。
    pub vpc_id: Option<i64>,
    /// 子网 ID。
    pub subnet_id: Option<i64>,
    /// 独享集群 ID。
    pub ex_cluster_id: Option<String>,
    /// 独享集群名称。
    pub ex_cluster_name: Option<String>,
}

/// 灾备实例信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DrInfo {
    /// 灾备实例状态。`0`：创建中，`1`：运行中，`4`：正在进行隔离操作，`5`：已隔离。
    pub status: Option<i64>,
    /// 可用区信息。
    pub zone: Option<String>,
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 地域信息。
    pub region: Option<String>,
    /// 实例同步状态。
    ///
    /// 可能的返回值为：`0` - 灾备未同步；`1` - 灾备同步中；`2` - 灾备同步成功；
    /// `3` - 灾备同步失败；`4` - 灾备同步修复中。
    pub sync_status: Option<i64>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 实例类型。
    pub instance_type: Option<u64>,
}

/// 云盘版节点信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterInfo {
    /// 节点 ID。
    pub node_id: Option<String>,
    /// 节点类型：主节点，从节点。示例值：`master`
    pub role: Option<String>,
    /// 地域。示例值：`ap-guangzhou`
    pub zone: Option<String>,
}

/// 分析引擎节点信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AnalysisNodeInfo {
    /// 节点 ID。
    pub node_id: Option<String>,
    /// 节点状态。示例值：`applying`、`normal`、`deleting`
    pub status: Option<String>,
    /// 数据加载状态。示例值：`Created`、`Running`、`Paused`、`Stopped`、`Removed`、`Error`
    pub data_status: Option<String>,
    /// CPU 核数，单位：核。
    pub cpu: Option<u64>,
    /// 内存大小，单位：MB。
    pub memory: Option<u64>,
    /// 磁盘大小，单位：GB。
    pub storage: Option<u64>,
    /// 节点所在可用区。
    pub zone: Option<String>,
    /// 数据同步错误信息。
    pub message: Option<String>,
}

/// 分析引擎实例版本升级信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeAnalysisInstanceVersionInfo {
    /// 版本升级灰度 IP。
    pub vip: Option<String>,
    /// 版本升级灰度端口。
    pub vport: Option<u64>,
    /// 升级之后版本。
    pub engine_version: Option<String>,
    /// 实例升级灰度时间。官方描述单位为天，但示例值为 `1778331353`，请以实际返回为准。
    pub expire_time: Option<i64>,
}

/// 实例详细信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceInfo {
    /// 外网状态，可能的返回值为：`0` - 未开通外网；`1` - 已开通外网；`2` - 已关闭外网。
    pub wan_status: Option<i64>,
    /// 可用区信息。
    pub zone: Option<String>,
    /// 初始化标志，可能的返回值为：`0` - 未初始化；`1` - 已初始化。
    pub init_flag: Option<i64>,
    /// 只读 vip 信息。单独开通只读实例访问的只读实例才有该字段。
    pub ro_vip_info: Option<RoVipInfo>,
    /// 内存容量，单位为 MB。
    pub memory: Option<u64>,
    /// 实例状态，可能的返回值：`0` - 创建中；`1` - 运行中；`4` - 正在进行隔离操作；`5` - 已隔离。
    pub status: Option<i64>,
    /// 私有网络 ID，例如：`51102`。
    pub vpc_id: Option<i64>,
    /// 备机信息。
    pub slave_info: Option<SlaveInfo>,
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 硬盘容量，单位为 GB。
    pub volume: Option<u64>,
    /// 自动续费标志。
    ///
    /// 可能的返回值：`0` - 未开通自动续费；`1` - 已开通自动续费；`2` - 已关闭自动续费。
    pub auto_renew: Option<i64>,
    /// 数据复制方式。`0` - 异步复制；`1` - 半同步复制；`2` - 强同步复制。
    pub protect_mode: Option<u64>,
    /// 只读组详细信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ro_groups: Vec<RoGroup>,
    /// 子网 ID，例如：`2333`。
    pub subnet_id: Option<i64>,
    /// 实例类型，可能的返回值：`1` - 主实例；`2` - 灾备实例；`3` - 只读实例。
    pub instance_type: Option<u64>,
    /// 项目 ID。
    pub project_id: Option<i64>,
    /// 地域信息。
    pub region: Option<String>,
    /// 实例到期时间。
    pub deadline_time: Option<String>,
    /// 可用区部署方式。可能的值为：`0` - 单可用区；`1` - 多可用区。
    pub deploy_mode: Option<u64>,
    /// 实例任务状态。
    ///
    /// `0` - 没有任务，`1` - 升级中，`2` - 数据导入中，`3` - 开放 Slave 中，`4` - 外网访问开通中，
    /// `5` - 批量操作执行中，`6` - 回档中，`7` - 外网访问关闭中，`8` - 密码修改中，
    /// `9` - 实例名修改中，`10` - 重启中，`12` - 自建迁移中，`13` - 删除库表中，
    /// `14` - 灾备实例创建同步中，`15` - 升级待切换，`16` - 升级切换中，`17` - 升级切换完成。
    pub task_status: Option<i64>,
    /// 主实例详细信息。
    pub master_info: Option<MasterInfo>,
    /// 实例类型。示例值：`UNIVERSAL`
    pub device_type: Option<String>,
    /// 内核版本。
    pub engine_version: Option<String>,
    /// 实例名称。
    pub instance_name: Option<String>,
    /// 灾备实例详细信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dr_info: Vec<DrInfo>,
    /// 外网域名。
    pub wan_domain: Option<String>,
    /// 外网端口号。
    pub wan_port: Option<u64>,
    /// 付费类型，可能的返回值：`0` - 包年包月；`1` - 按量计费。
    pub pay_type: Option<u64>,
    /// 实例创建时间。
    pub create_time: Option<String>,
    /// 实例 IP。
    pub vip: Option<String>,
    /// 端口号。
    pub vport: Option<u64>,
    /// 磁盘写入是否被锁定（实例数据写入量已经超过磁盘配额）。`0` - 未被锁定，`1` - 已被锁定。
    pub cdb_error: Option<i64>,
    /// 私有网络描述符，例如：`vpc-5v8wn9mg`。
    pub uniq_vpc_id: Option<String>,
    /// 子网描述符，例如：`subnet-1typ0s7d`。
    pub uniq_subnet_id: Option<String>,
    /// 物理 ID。
    pub physical_id: Option<String>,
    /// 核心数。
    pub cpu: Option<u64>,
    /// 每秒查询数量。
    pub qps: Option<u64>,
    /// 可用区中文名称。
    pub zone_name: Option<String>,
    /// 物理机型。
    pub device_class: Option<String>,
    /// 置放群组 ID。
    pub deploy_group_id: Option<String>,
    /// 可用区 ID。
    pub zone_id: Option<i64>,
    /// 节点数。
    pub instance_nodes: Option<u64>,
    /// 标签列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tag_list: Vec<TagInfoItem>,
    /// 金融围拢 ID。
    pub cage_id: Option<String>,
    /// 引擎类型。示例值：`InnoDB`
    pub engine_type: Option<String>,
    /// 最大延迟阈值。
    pub max_delay_time: Option<u64>,
    /// 实例磁盘类型，仅云盘版和单节点（云盘）实例才会返回有效值。
    ///
    /// - `CLOUD_HSSD`：增强型 SSD 云硬盘
    /// - `CLOUD_SSD`：SSD 云硬盘
    /// - 空字符串，且 `device_type` 值为 `UNIVERSAL` 或 `EXCLUSIVE`：本地 SSD 盘
    pub disk_type: Option<String>,
    /// 当前扩容的 CPU 核心数。
    pub expand_cpu: Option<u64>,
    /// 云盘版实例节点信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cluster_info: Vec<ClusterInfo>,
    /// 分析引擎节点列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub analysis_node_infos: Vec<AnalysisNodeInfo>,
    /// 设备带宽，单位 G。当 `device_class` 不为空时此参数才有效。
    ///
    /// 例：`25` 表示当前设备带宽为 25G；`10` 表示当前设备带宽为 10G。
    pub device_bandwidth: Option<u64>,
    /// 实例销毁保护状态，`on` 表示开启保护，否则为关闭保护。
    pub destroy_protect: Option<String>,
    /// 云盘版实例才使用该值。`on` 表示磁盘加密，否则为不加密。
    pub disk_encryption: Option<String>,
    /// TDSQL 引擎参数。
    pub cpu_model: Option<String>,
    /// 分析引擎实例版本升级信息。
    pub analysis_upgrade_version_info: Option<UpgradeAnalysisInstanceVersionInfo>,
}

/// 一键迁移云盘版只读实例信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MigrateClusterRoInfo {
    /// 只读实例名称。示例值：`cdbro-khe2cddd`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_instance_id: Option<String>,
    /// 只读实例 CPU 核数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu: Option<u64>,
    /// 只读实例内存大小，单位：MB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub memory: Option<u64>,
    /// 只读实例硬盘大小，单位：GB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub volume: Option<u64>,
    /// 磁盘类型。`CLOUD_SSD`：SSD 云硬盘；`CLOUD_HSSD`：增强型 SSD 云硬盘。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_type: Option<String>,
    /// 可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 迁移实例类型。
    ///
    /// 支持值包括：`CLOUD_NATIVE_CLUSTER` - 云盘版标准型实例，
    /// `CLOUD_NATIVE_CLUSTER_EXCLUSIVE` - 云盘版加强型实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 只读实例所在 RO 组，例：`cdbrg-xxx`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_id: Option<String>,
    /// 实例当前告警策略 ID 数组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub src_alarm_policy_list: Option<Vec<i64>>,
}

/// 迁移云盘版校验结果
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckMigrateResult {
    /// 校验名称。
    pub name: Option<String>,
    /// 校验结果，通过为 `pass`，失败为 `fail`。
    pub status: Option<String>,
    /// 校验结果描述。
    pub desc: Option<String>,
}

/// 实例地址信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AddressInfo {
    /// 地址的资源 ID 标识。
    pub resource_id: Option<String>,
    /// 地址所在的 vpc。
    pub uniq_vpc_id: Option<String>,
    /// 地址所在的子网。
    pub uniq_subnet_id: Option<String>,
    /// 地址的 vip。
    pub vip: Option<String>,
    /// 地址的端口。
    #[serde(rename = "VPort")]
    pub vport: Option<u64>,
    /// 外网地址域名。
    pub wan_domain: Option<String>,
    /// 外网地址端口。
    pub wan_port: Option<u64>,
}

/// 云盘版实例节点信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClusterNodeInfo {
    /// 节点 ID。
    pub node_id: Option<String>,
    /// 节点的角色。示例值：`master`/`ro`
    pub role: Option<String>,
    /// 节点所在可用区。
    pub zone: Option<String>,
    /// 节点的权重。
    pub weight: Option<u64>,
    /// 节点状态。
    pub status: Option<String>,
}

/// 实例事件信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstEventInfo {
    /// 事件名称。
    pub event_name: Option<String>,
    /// 事件状态。
    pub event_status: Option<String>,
    /// 事件发生时间。
    pub occur_time: Option<String>,
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 节点 ID。
    pub node_id: Option<String>,
}

/// 修改计费模式时的包年包月参数
///
/// 如果需要从按量计费转为包年包月，则需指定时长和自动续费标志。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InstanceChargePrepaid {
    /// 购买实例的时长，单位：月。
    ///
    /// 取值范围：1、2、3、4、5、6、7、8、9、10、11、12、24、36、48、60。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub period: Option<u64>,
    /// 自动续费标识，`0`：不自动续费，`1`：自动续费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_flag: Option<u64>,
}
