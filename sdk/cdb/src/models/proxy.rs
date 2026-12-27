//! 数据库代理相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 节点规格配置
///
/// 数据库代理支持的节点规格为：2C4000MB、4C8000MB、8C16000MB。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ProxyNodeCustom {
    /// 节点个数。
    pub node_count: u64,
    /// 单个代理节点核数，单位：核。
    pub cpu: u64,
    /// 单个代理节点内存数，单位：MB。
    pub mem: u64,
    /// 节点地域。示例值：`ap-guangzhou`
    #[builder(into)]
    pub region: String,
    /// 节点可用区。示例值：`ap-guangzhou-1`
    #[builder(into)]
    pub zone: String,
}

/// 代理实例
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProxyInst {
    /// 实例 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 实例名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 实例类型：`1` master 主实例；`2` ro 只读实例；`3` dr 灾备实例；`4` sdr 小灾备实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_type: Option<u64>,
    /// 实例状态，可能的返回值：`0` - 创建中；`1` - 运行中；`4` - 隔离中；`5` - 已隔离。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<u64>,
    /// 只读权重。如果权重为系统自动分配，该值不生效，只代表是否启用该实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub weight: Option<u64>,
    /// 实例所属地域。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub region: Option<String>,
    /// 实例所属可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 实例节点 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub inst_node_id: Option<String>,
    /// 节点角色。示例值：`master`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub inst_node_role: Option<String>,
}

/// 代理节点权重分布
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProxyAllocation {
    /// 代理节点所属地域。
    #[builder(into)]
    pub region: String,
    /// 代理节点所属可用区。
    #[builder(into)]
    pub zone: String,
    /// 代理实例分布。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub proxy_instance: Vec<ProxyInst>,
}

/// 代理节点
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProxyNode {
    /// 代理节点 ID。
    pub proxy_id: Option<String>,
    /// CPU 核数。
    pub cpu: Option<u64>,
    /// 内存大小，单位为 MB。
    pub mem: Option<u64>,
    /// 节点状态，`0` - 初始化中，`1` - 在线中，`2` - 下线中，`3` - 销毁中，`4` - 故障恢复中，
    /// `5` - 节点故障，`6` - 切换中。官方示例值：`online`
    pub status: Option<String>,
    /// 代理节点可用区。
    pub zone: Option<String>,
    /// 代理节点地域。
    pub region: Option<String>,
    /// 连接数。
    pub connection: Option<u64>,
}

/// 数据库代理地址信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProxyAddress {
    /// 代理组地址 ID。
    pub proxy_address_id: Option<String>,
    /// 私有网络 ID。
    pub uniq_vpc_id: Option<String>,
    /// 私有子网 ID。
    pub uniq_subnet_id: Option<String>,
    /// IP 地址。
    pub vip: Option<String>,
    /// 端口。
    #[serde(rename = "VPort")]
    pub v_port: Option<u64>,
    /// 权重分配模式。系统自动分配：`system`；自定义：`custom`。
    pub weight_mode: Option<String>,
    /// 是否开启延迟剔除。
    pub is_kick_out: Option<bool>,
    /// 最小保留数量，最小取值：`0`。
    pub min_count: Option<u64>,
    /// 延迟剔除阈值，最小取值：`0`。
    pub max_delay: Option<u64>,
    /// 是否自动添加 RO。
    pub auto_add_ro: Option<bool>,
    /// 是否是只读。
    pub read_only: Option<bool>,
    /// 是否开启事务分离。
    pub trans_split: Option<bool>,
    /// 是否开启故障转移。
    pub fail_over: Option<bool>,
    /// 是否开启连接池。
    pub connection_pool: Option<bool>,
    /// 描述。
    pub desc: Option<String>,
    /// 实例读权重分配。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub proxy_allocation: Vec<ProxyAllocation>,
    /// 接入模式。
    ///
    /// - `nearby`：就近访问
    /// - `balance`：均衡分配
    /// - `direct_nearby`：纯网络转发就近访问
    /// - `direct_balance`：纯网络转发均衡分配
    pub access_mode: Option<String>,
    /// 是否开启自动负载均衡。
    pub auto_load_balance: Option<bool>,
    /// 是否把 libra 当作 RO 节点。
    pub ap_node_as_ro_node: Option<bool>,
    /// libra 节点故障，是否转发给其他节点。
    pub ap_query_to_other_node: Option<bool>,
    /// 地址所在地域名。
    pub region: Option<String>,
}

/// 代理组详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProxyGroupInfo {
    /// 代理组 ID。
    pub proxy_group_id: Option<String>,
    /// 代理版本。
    pub proxy_version: Option<String>,
    /// 代理支持升级版本。
    pub support_upgrade_proxy_version: Option<String>,
    /// 代理状态。`0` - 初始化中，`1` - 在线中，`2` - 在线中-读写分离中，`3` - 下线，`4` - 销毁。
    /// 官方示例值：`online`
    pub status: Option<String>,
    /// 代理任务状态。
    ///
    /// `Upgrading` - 升级中，`UpgradeTo` - 升级待切换，`UpgradeSwitching` - 升级切换中，
    /// `ProxyCreateAddress` - 配置地址中，`ProxyModifyAddress` - 修改地址中，`ProxyCloseAddress` - 关闭地址中。
    pub task_status: Option<String>,
    /// 代理组节点信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub proxy_node: Vec<ProxyNode>,
    /// 代理组地址信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub proxy_address: Vec<ProxyAddress>,
    /// 连接池阈值。
    pub connection_pool_limit: Option<u64>,
    /// 支持创建地址。
    pub support_create_proxy_address: Option<bool>,
    /// 支持升级代理版本所需的 cdb 版本。
    pub support_upgrade_proxy_mysql_version: Option<String>,
}

/// proxy 配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomConfig {
    /// 设备。示例值：`CUSTOM`
    pub device: Option<String>,
    /// 类型。示例值：`cdb`
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    /// 设备类型。示例值：`UNIVERSAL`
    pub device_type: Option<String>,
    /// 内存，单位为 MB。
    pub memory: Option<u64>,
    /// 核数。
    pub cpu: Option<u64>,
}

/// 权重分配规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Rule {
    /// 划分上限。
    pub less_than: Option<u64>,
    /// 权重。
    pub weight: Option<u64>,
}

/// `AdjustCdbProxy` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90590>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AdjustCdbProxyRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 节点规格配置。
    #[builder(into)]
    pub proxy_node_custom: Vec<ProxyNodeCustom>,
    /// 重新负载均衡：`auto`（自动），`manual`（手动）。
    #[builder(into)]
    pub reload_balance: String,
    /// 升级切换时间。
    ///
    /// - `nowTime`：升级完成时
    /// - `timeWindow`：维护时间内
    /// - `rollUpgrade`：滚动升级
    #[builder(into)]
    pub upgrade_time: String,
    /// 滚动升级或平滑变配等待时间，取值范围：`[0, 3600]`，单位：秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub roll_upgrade_waiting_time: Option<u64>,
}

/// `AdjustCdbProxy` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90590>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdjustCdbProxyResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `AdjustCdbProxyAddress` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90589>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AdjustCdbProxyAddressRequest {
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 权重分配模式。系统自动分配：`system`；自定义：`custom`。
    #[builder(into)]
    pub weight_mode: String,
    /// 是否开启延迟剔除。
    pub is_kick_out: bool,
    /// 最小保留数量，最小取值：`0`。当 `is_kick_out` 为 `true` 时才有效。
    pub min_count: u64,
    /// 延迟剔除阈值，取值范围：`[1, 10000]`，整数。
    pub max_delay: u64,
    /// 是否开启故障转移。
    pub fail_over: bool,
    /// 是否自动添加 RO。
    pub auto_add_ro: bool,
    /// 是否是只读。
    pub read_only: bool,
    /// 代理组地址 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_address_id: String,
    /// 是否开启事务分离，默认值 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub trans_split: Option<bool>,
    /// 是否开启连接池，默认关闭。
    ///
    /// 如需使用数据库代理连接池能力，MySQL 8.0 主实例的内核小版本要大于等于 MySQL 8.0 20230630。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub connection_pool: Option<bool>,
    /// 读写权重分配。如果 `weight_mode` 传的是 `system`，则传入的权重不生效，由系统分配默认权重。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_allocation: Option<Vec<ProxyAllocation>>,
    /// 是否开启自适应负载均衡，默认关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_load_balance: Option<bool>,
    /// 访问模式。
    ///
    /// - `nearby`：就近访问
    /// - `balance`：均衡分配
    /// - `direct_nearby`：纯网络转发就近访问
    /// - `direct_balance`：纯网络转发均衡分配
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub access_mode: Option<String>,
    /// 是否将 libra 节点当作普通 RO 节点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ap_node_as_ro_node: Option<bool>,
    /// libra 节点故障，是否转发给其他节点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ap_query_to_other_node: Option<bool>,
}

/// `AdjustCdbProxyAddress` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90589>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdjustCdbProxyAddressResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `CloseCDBProxy` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68171>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloseCDBProxyRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_group_id: Option<String>,
    /// 是否只关闭读写分离，默认为 `false`。
    #[serde(rename = "OnlyCloseRW", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub only_close_rw: Option<bool>,
}

/// `CloseCdbProxyAddress` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90588>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloseCdbProxyAddressRequest {
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 代理组地址 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_address_id: String,
}

/// `CreateCdbProxy` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90587>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCdbProxyRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 私有网络 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub uniq_vpc_id: String,
    /// 私有子网 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub uniq_subnet_id: String,
    /// 节点规格配置。节点个数、可用区等参数项均为必填，如未填写完整，可能会创建失败。
    #[builder(into)]
    pub proxy_node_custom: Vec<ProxyNodeCustom>,
    /// 安全组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group: Option<Vec<String>>,
    /// 描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub desc: Option<String>,
    /// 连接池阈值。
    ///
    /// 如需使用数据库代理连接池能力，MySQL 8.0 主实例的内核小版本要大于等于 MySQL 8.0 20230630。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub connection_pool_limit: Option<u64>,
    /// 指定要购买的 proxy 内核版本。不填则默认发货最新版本的 proxy。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_version: Option<String>,
}

/// `CreateCdbProxy` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90587>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCdbProxyResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `CreateCdbProxyAddress` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90586>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCdbProxyAddressRequest {
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 权重分配模式。系统自动分配：`system`；自定义：`custom`。
    #[builder(into)]
    pub weight_mode: String,
    /// 是否开启延迟剔除。
    pub is_kick_out: bool,
    /// 最小保留数量，最小取值：`0`。
    pub min_count: u64,
    /// 延迟剔除阈值，范围：1 - 10000，整数。
    pub max_delay: u64,
    /// 是否开启故障转移。
    pub fail_over: bool,
    /// 是否自动添加 RO。
    pub auto_add_ro: bool,
    /// 是否是只读。
    pub read_only: bool,
    /// 是否开启事务分离。
    pub trans_split: bool,
    /// 读写权重分配。
    #[builder(into)]
    pub proxy_allocation: Vec<ProxyAllocation>,
    /// 私有网络 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub uniq_vpc_id: String,
    /// 私有子网 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub uniq_subnet_id: String,
    /// 是否开启连接池，默认关闭。
    ///
    /// 如需使用数据库代理连接池能力，MySQL 8.0 主实例的内核小版本要大于等于 MySQL 8.0 20230630。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub connection_pool: Option<bool>,
    /// 描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub desc: Option<String>,
    /// IP 地址。不填则默认为所选 VPC 下支持的随机一个 IP。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vip: Option<String>,
    /// 端口，默认值 `3306`。
    #[serde(rename = "VPort", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub v_port: Option<u64>,
    /// 安全组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group: Option<Vec<String>>,
    /// 连接池类型，`connection_pool` 为 `true` 时生效。
    ///
    /// 可选值：`transaction`（事务级别连接池）、`connection`（会话级别连接池），默认值：`connection`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub connection_pool_type: Option<String>,
    /// 是否开启自适应负载均衡，默认关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_load_balance: Option<bool>,
    /// 接入模式，默认值：`nearBy`。
    ///
    /// - `nearBy`：就近访问
    /// - `balance`：均衡分配
    /// - `direct_nearby`：纯网络转发就近访问
    /// - `direct_balance`：纯网络转发均衡分配
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub access_mode: Option<String>,
}

/// `CreateCdbProxyAddress` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90586>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCdbProxyAddressResponse {
    /// 异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `DescribeCdbProxyInfo` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90585>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCdbProxyInfoRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 代理组 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_group_id: Option<String>,
}

/// `DescribeCdbProxyInfo` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90585>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCdbProxyInfoResponse {
    /// 代理组数量。
    pub count: Option<u64>,
    /// 代理组信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub proxy_infos: Vec<ProxyGroupInfo>,
}

/// `DescribeProxyCustomConf` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68168>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeProxyCustomConfRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 分页偏移量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量限制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeProxyCustomConf` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68168>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeProxyCustomConfResponse {
    /// 代理配置数。
    pub count: Option<u64>,
    /// 权重限制。
    pub weight_rule: Option<Rule>,
    /// 代理配置。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_conf_info: Vec<CustomConfig>,
}

/// `DescribeProxySupportParam` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90584>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeProxySupportParamRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeProxySupportParam` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90584>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeProxySupportParamResponse {
    /// 支持最大代理版本。
    pub proxy_version: Option<String>,
    /// 是否支持连接池。
    pub support_pool: Option<bool>,
    /// 连接池最小值。
    pub pool_min: Option<u64>,
    /// 连接池最大值。
    pub pool_max: Option<u64>,
    /// 是否支持事务拆分。
    pub support_trans_split: Option<bool>,
    /// 支持连接池的最小代理版本。
    pub support_pool_min_version: Option<String>,
    /// 支持事务拆分的最小代理版本。
    pub support_trans_split_min_version: Option<String>,
    /// 是否支持设置只读。
    pub support_read_only: Option<bool>,
    /// 是否自动均衡负载。
    pub support_auto_load_balance: Option<bool>,
    /// 是否支持接入模式。
    pub support_access_mode: Option<bool>,
}

/// `ModifyCdbProxyAddressDesc` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90583>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCdbProxyAddressDescRequest {
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 代理组地址 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_address_id: String,
    /// 描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub desc: Option<String>,
}

/// `ModifyCdbProxyAddressVipAndVPort` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90582>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCdbProxyAddressVipAndVPortRequest {
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 代理组地址 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_address_id: String,
    /// 私有网络 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub uniq_vpc_id: String,
    /// 私有子网 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub uniq_subnet_id: String,
    /// IP 地址。若不填写则自动分配子网下的可用 IP。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vip: Option<String>,
    /// 端口。默认值 `3306`，取值范围：1024 - 65535。
    #[serde(rename = "VPort", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub v_port: Option<u64>,
    /// 旧 IP 地址回收时间。单位：小时，默认值：`24`，取值范围：0 - 168。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub release_duration: Option<u64>,
}

/// `ModifyCdbProxyParam` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/90581>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCdbProxyParamRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 连接池阈值。取值范围：大于 0，小于等于 300。
    ///
    /// 如需使用数据库代理连接池能力，MySQL 8.0 主实例的内核小版本要大于等于 MySQL 8.0 20230630。
    pub connection_pool_limit: u64,
}

/// `ReloadBalanceProxyNode` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68163>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReloadBalanceProxyNodeRequest {
    /// 代理组 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 代理组地址 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    ///
    /// - 对于双节点实例而言，此参数为非必填，如果不传则会对所有代理组地址进行负载均衡。
    /// - 对于云盘版实例而言，此参数为必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_address_id: Option<String>,
}

/// `SwitchCDBProxy` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68162>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SwitchCDBProxyRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库代理 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
}

/// `UpgradeCDBProxyVersion` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68160>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpgradeCDBProxyVersionRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 数据库代理 ID。可通过 `DescribeCdbProxyInfo` 接口获取。
    #[builder(into)]
    pub proxy_group_id: String,
    /// 数据库代理当前版本。
    #[builder(into)]
    pub src_proxy_version: String,
    /// 数据库代理升级版本。
    #[builder(into)]
    pub dst_proxy_version: String,
    /// 升级切换时间。
    ///
    /// - `nowTime`：升级完成时
    /// - `timeWindow`：实例维护时间
    /// - `rollUpgrade`：滚动升级
    #[builder(into)]
    pub upgrade_time: String,
    /// 滚动升级等待时间，取值范围：`[10, 3600]`，单位：秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub roll_upgrade_waiting_time: Option<u64>,
}

/// `UpgradeCDBProxyVersion` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68160>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeCDBProxyVersionResponse {
    /// 异步处理 ID。
    pub async_request_id: Option<String>,
}
