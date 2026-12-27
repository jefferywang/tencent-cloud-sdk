//! 实例创建、变配、询价与列表查询接口的请求与响应。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

use super::common::{ClusterTopology, TagInfo};
use super::instance_types::{
    AutoStrategy, InstanceInfo, ParamInfo, RoGroup, Tag, UpgradeEngineVersionParams,
};

/// `CreateDBInstance` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15871>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDBInstanceRequest {
    /// 实例内存大小，单位：MB，请使用 `DescribeCdbZoneConfig` 接口获取可创建的内存规格。
    pub memory: u64,
    /// 实例硬盘大小，单位：GB，请使用 `DescribeCdbZoneConfig` 接口获取可创建的硬盘范围。
    pub volume: u64,
    /// 实例时长，单位：月，可选值包括 `[1,2,3,4,5,6,7,8,9,10,11,12,24,36]`。
    pub period: u64,
    /// 实例数量，最小值 `1`，最大值为 `100`。
    pub goods_num: u64,
    /// 可用区信息，请使用 `DescribeCdbZoneConfig` 接口获取可创建的可用区。
    ///
    /// 若创建单节点、双节点、三节点、四节点实例，此参数为必填项，若不指定可用区，则系统会自动选择一个可用区
    /// （可能不是您希望部署的可用区）；若创建云盘版集群实例，此参数不填，请通过参数 `cluster_topology`
    /// 进行读写节点和只读节点的可用区配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 私有网络 ID。
    ///
    /// 如果创建的是云盘版实例，此参数为必填且为私有网络类型。若此项不填，则系统会选择默认的 VPC。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_vpc_id: Option<String>,
    /// 私有网络下的子网 ID，如果设置了 `uniq_vpc_id`，则该参数必填。
    ///
    /// 若此项不填，则系统会选择默认 VPC 下的默认子网。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_subnet_id: Option<String>,
    /// 项目 ID，不填为默认项目。购买只读实例和灾备实例时，项目 ID 默认和主实例保持一致。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub project_id: Option<i64>,
    /// 自定义端口，端口支持范围：`[1024-65535]`。若此项不填，则默认为 `3306`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub port: Option<u64>,
    /// 实例类型，不填会默认选择 `master`。
    ///
    /// 支持值包括：`master` - 表示主实例，`dr` - 表示灾备实例，`ro` - 表示只读实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_role: Option<String>,
    /// 实例 ID，购买只读实例或灾备实例时必填，该字段表示只读实例或灾备实例的主实例 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub master_instance_id: Option<String>,
    /// MySQL 版本，值包括：`5.5`、`5.6`、`5.7` 和 `8.0`。
    ///
    /// 创建非云盘版实例时，请根据需要指定实例版本（推荐 `5.7` 或 `8.0`），若此参数不填，则默认值为 `8.0`；
    /// 若创建的是云盘版实例，则此参数仅能指定为 `5.7` 或 `8.0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_version: Option<String>,
    /// 设置 root 账号密码。敏感字段，受 [`SecretString`] 保护。
    ///
    /// 密码规则：8 - 64 个字符，至少包含字母、数字、字符（支持的字符：`_+-&=!@#$%^*()`）中的两种。
    /// 购买主实例时可指定该参数，购买只读实例或者灾备实例时指定该参数无意义。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 数据复制方式，默认为 `0`。`0` - 表示异步复制，`1` - 表示半同步复制，`2` - 表示强同步复制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protect_mode: Option<u64>,
    /// 多可用区域，默认为 `0`。`0` - 表示单可用区，`1` - 表示多可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_mode: Option<u64>,
    /// 备库 1 的可用区信息。
    ///
    /// 双节点、三节点、四节点实例请指定此参数值，若不指定，则默认为 `zone` 的值；
    /// 云盘版实例此参数可不填，请通过参数 `cluster_topology` 进行配置；
    /// 单节点实例为单可用区，无需指定此参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub slave_zone: Option<String>,
    /// 参数列表。可通过 `DescribeDefaultParams` 接口查询支持设置的参数。
    ///
    /// 表名大小写敏感可通过参数 `lower_case_table_names` 进行设置，`0` 表示开启，`1` 表示关闭，
    /// 默认值为 `0`。MySQL 8.0 版本的实例只能在创建实例时设置该参数，创建后无法修改；
    /// 其他数据库版本的实例支持在创建实例后修改。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_list: Option<Vec<ParamInfo>>,
    /// 备库 2 的可用区信息，默认为空。购买三节点主实例、四节点主实例时可指定该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_zone: Option<String>,
    /// 自动续费标记，可选值为：`0` - 不自动续费；`1` - 自动续费。默认为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_renew_flag: Option<u64>,
    /// 主实例地域信息，购买灾备、RO 实例时，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub master_region: Option<String>,
    /// 安全组参数，可使用 `DescribeProjectSecurityGroups` 接口查询某个项目的安全组详情。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group: Option<Vec<String>>,
    /// 只读实例参数。购买只读实例时，该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group: Option<RoGroup>,
    /// 实例名称。
    ///
    /// 一次购买多个实例命名会用后缀数字区分，例如名称为 `db`、数量为 3 时，
    /// 实例命名分别为 `db1`、`db2`、`db3`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 实例标签信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_tags: Option<Vec<TagInfo>>,
    /// 置放群组 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_group_id: Option<String>,
    /// 用于保证请求幂等性的字符串。
    ///
    /// 该字符串由客户生成，需保证不同请求之间在 48 小时内唯一，最大值不超过 64 个 ASCII 字符。
    /// 若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 实例隔离类型。若此参数不指定，则默认为通用型实例。
    ///
    /// - `UNIVERSAL`：通用型实例
    /// - `EXCLUSIVE`：独享型实例
    /// - `CLOUD_NATIVE_CLUSTER`：云盘版标准型
    /// - `CLOUD_NATIVE_CLUSTER_EXCLUSIVE`：云盘版加强型
    /// - `CLOUD_NATIVE_CLUSTER_ULTRA`：云盘版旗舰型
    ///
    /// 如果创建的是云盘版实例，此参数为必填。如果创建的是单节点实例，此参数请填写为
    /// `CLOUD_NATIVE_CLUSTER`，并指定参数 `instance_nodes` 等于 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 参数模板 ID。
    ///
    /// 使用自定义参数模板时传入自定义参数模板 ID；使用默认参数模板时传入 ID 无效，
    /// 需设置 `param_template_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_template_id: Option<i64>,
    /// 告警策略 ID 数组。腾讯云可观测平台 `DescribeAlarmPolicy` 接口返回的 `OriginId`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_policy_list: Option<Vec<i64>>,
    /// 实例节点数。
    ///
    /// 对于 RO 和单节点实例，该值默认为 `1`。如果需要购买三节点实例，请将该值设置为 `3`，或指定
    /// `backup_zone` 参数；当购买主实例，且未指定该参数和 `backup_zone` 参数时，该值默认是 `2`，
    /// 即购买双节点实例；如果需要购买四节点实例，请将该值设置为 `4`，或指定 `fourth_zone` 参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_nodes: Option<u64>,
    /// 实例 CPU 核数。
    ///
    /// 当内存规格存在多种 CPU 配置时（如 64000MB 内存对应 8 核/16 核/32 核），必须传入该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu: Option<u64>,
    /// 是否自动发起灾备同步功能，默认为 `0`。该参数仅对购买灾备实例生效。
    ///
    /// 可选值为：`0` - 不自动发起灾备同步；`1` - 自动发起灾备同步。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_sync_flag: Option<u64>,
    /// 金融围拢 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cage_id: Option<String>,
    /// 默认参数模板类型。`HIGH_STABILITY` - 高稳定模板，`HIGH_PERFORMANCE` - 高性能模板。
    ///
    /// 如需使用云数据库 MySQL 默认参数模板，请设置该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_template_type: Option<String>,
    /// 告警策略名数组，例如：`["policy-uyoee9wg"]`。`alarm_policy_list` 不为空时该参数无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_policy_id_list: Option<Vec<String>>,
    /// 是否只预检此次请求，默认为 `false`。
    ///
    /// `true`：发送检查请求，不会创建实例。检查项包括是否填写了必需参数，请求格式，业务限制等。
    /// 如果检查不通过，则返回对应错误码；如果检查通过，则返回 `RequestId`。
    /// `false`：发送正常请求，通过检查后直接创建实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 实例引擎类型，默认为 `InnoDB`，支持值包括：`InnoDB`、`RocksDB`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_type: Option<String>,
    /// 指定实例的 IP 列表。仅支持主实例指定，按实例顺序，不足则按未指定处理。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vips: Option<Vec<String>>,
    /// 云盘版实例的数据保护空间大小，单位 GB，设置范围 1 - 10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_protect_volume: Option<u64>,
    /// 云盘版实例的节点拓扑配置。
    ///
    /// 若购买的是云盘版实例，此参数为必填，需设置云盘版实例的 RW 和 RO 节点拓扑，
    /// RO 节点范围是 1 - 5 个，请至少设置 1 个 RO 节点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_topology: Option<ClusterTopology>,
    /// 磁盘类型，单节点（云盘版）或者云盘版实例可以指定此参数。
    ///
    /// `CLOUD_SSD` 表示 SSD 云硬盘，`CLOUD_HSSD` 表示增强型 SSD 云硬盘，`CLOUD_PREMIUM` 表示高性能云硬盘。
    /// 不同实例的硬盘类型所支持的地域略有不同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_type: Option<String>,
    /// 是否对磁盘进行加密，仅云盘版实例支持该功能。指定为 `on` 表示开启加密，否则不加密。
    ///
    /// 购买只读实例、灾备实例、新克隆实例时该参数自动和主实例保持一致。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_encryption: Option<String>,
    /// 开启或关闭实例销毁保护。`on` - 开启，`off` - 关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub destroy_protect: Option<String>,
    /// 备库 3 的可用区信息，默认为空，购买四节点主实例时可指定该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fourth_zone: Option<String>,
    /// 弹性扩容参数。如果不传，则不开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_strategy: Option<AutoStrategy>,
    /// 支持半同步自定义降级。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub semi_sync_auto_degrade: Option<bool>,
}

impl CreateDBInstanceRequest {
    /// 暴露 root 账号密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password.as_ref().map(|v| v.expose_secret())
    }
}

/// `CreateDBInstance` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15871>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDBInstanceResponse {
    /// 计费子订单 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_ids: Vec<String>,
    /// 实例 ID 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_ids: Vec<String>,
}

/// `CreateDBInstanceHour` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15865>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDBInstanceHourRequest {
    /// 实例数量，最小值 `1`，最大值为 `100`。
    pub goods_num: u64,
    /// 实例内存大小，单位：MB，请使用 `DescribeCdbZoneConfig` 接口获取可创建的内存规格。
    pub memory: u64,
    /// 实例硬盘大小，单位：GB，请使用 `DescribeCdbZoneConfig` 接口获取可创建的硬盘范围。
    pub volume: u64,
    /// MySQL 版本，值包括：`5.5`、`5.6`、`5.7` 和 `8.0`。
    ///
    /// 创建非云盘版实例时，请根据需要指定实例版本（推荐 `5.7` 或 `8.0`），若此参数不填，则默认值为 `8.0`；
    /// 若创建的是云盘版实例，则此参数仅能指定为 `5.7` 或 `8.0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_version: Option<String>,
    /// 私有网络 ID。
    ///
    /// 如果创建的是云盘版实例，此参数为必填且为私有网络类型。若此项不填，则系统会选择默认的 VPC。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_vpc_id: Option<String>,
    /// 私有网络下的子网 ID，如果设置了 `uniq_vpc_id`，则该参数必填。
    ///
    /// 若此项不填，则系统会选择默认 VPC 下的默认子网。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_subnet_id: Option<String>,
    /// 项目 ID，不填为默认项目。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub project_id: Option<i64>,
    /// 可用区信息，请使用 `DescribeCdbZoneConfig` 接口获取可创建的可用区。
    ///
    /// 若创建单节点、双节点、三节点、四节点实例，此参数为必填项，若不指定可用区，则系统会自动选择一个可用区
    /// （可能不是您希望部署的可用区）；若创建云盘版集群实例，此参数不填，请通过参数 `cluster_topology`
    /// 进行读写节点和只读节点的可用区配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 实例 ID，购买只读实例或者灾备实例时必填，该字段表示只读实例或者灾备实例的主实例 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub master_instance_id: Option<String>,
    /// 实例类型，不填会默认选择 `master`。
    ///
    /// 支持值包括：`master` - 表示主实例，`dr` - 表示灾备实例，`ro` - 表示只读实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_role: Option<String>,
    /// 主实例地域信息，购买灾备、RO 实例时，该字段必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub master_region: Option<String>,
    /// 自定义端口，端口支持范围：`[1024-65535]`。不填则默认为 `3306`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub port: Option<u64>,
    /// 设置 root 账号密码。敏感字段，受 [`SecretString`] 保护。
    ///
    /// 密码规则：8 - 64 个字符，至少包含字母、数字、字符（支持的字符：`_+-&=!@#$%^*()`）中的两种。
    /// 购买主实例时可指定该参数，购买只读实例或者灾备实例时指定该参数无意义。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 参数列表。可通过 `DescribeDefaultParams` 接口查询支持设置的参数。
    ///
    /// 表名大小写敏感可通过参数 `lower_case_table_names` 进行设置，`0` 表示开启，`1` 表示关闭，
    /// 默认值为 `0`。MySQL 8.0 版本的实例只能在创建实例时设置该参数，创建后无法修改；
    /// 其他数据库版本的实例支持在创建实例后修改。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_list: Option<Vec<ParamInfo>>,
    /// 数据复制方式，默认为 `0`。`0` - 表示异步复制，`1` - 表示半同步复制，`2` - 表示强同步复制。
    ///
    /// 购买主实例时可指定该参数，购买只读实例或者灾备实例时指定该参数无意义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protect_mode: Option<u64>,
    /// 多可用区域，默认为 `0`。`0` - 表示单可用区，`1` - 表示多可用区。
    ///
    /// 购买主实例时可指定该参数，购买只读实例或者灾备实例时指定该参数无意义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_mode: Option<u64>,
    /// 备库 1 的可用区信息。
    ///
    /// 双节点、三节点、四节点实例请指定此参数值，若不指定，则默认为 `zone` 的值；
    /// 云盘版实例此参数可不填，请通过参数 `cluster_topology` 进行配置；
    /// 单节点实例为单可用区，无需指定此参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub slave_zone: Option<String>,
    /// 备库 2 的可用区信息，默认为空。购买三节点主实例、四节点主实例时可指定该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_zone: Option<String>,
    /// 安全组参数，可使用 `DescribeProjectSecurityGroups` 接口查询某个项目的安全组详情。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group: Option<Vec<String>>,
    /// 只读实例信息。购买只读实例时，该参数必传。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group: Option<RoGroup>,
    /// 购买按量计费实例该字段无意义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_renew_flag: Option<u64>,
    /// 实例名称。
    ///
    /// 一次购买多个实例命名会用后缀数字区分，例如名称为 `db`、数量为 3 时，
    /// 实例命名分别为 `db1`、`db2`、`db3`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 实例标签信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_tags: Option<Vec<TagInfo>>,
    /// 置放群组 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_group_id: Option<String>,
    /// 用于保证请求幂等性的字符串。
    ///
    /// 该字符串由客户生成，需保证不同请求之间在 48 小时内唯一，最大值不超过 64 个 ASCII 字符。
    /// 若不指定该参数，则无法保证请求的幂等性。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 实例隔离类型。若此参数不指定，则默认为通用型实例。
    ///
    /// - `UNIVERSAL`：通用型实例
    /// - `EXCLUSIVE`：独享型实例
    /// - `CLOUD_NATIVE_CLUSTER`：云盘版标准型
    /// - `CLOUD_NATIVE_CLUSTER_EXCLUSIVE`：云盘版加强型
    /// - `CLOUD_NATIVE_CLUSTER_ULTRA`：云盘版旗舰型
    ///
    /// 如果创建的是云盘版实例，此参数为必填。如果创建的是单节点实例，此参数请填写为
    /// `CLOUD_NATIVE_CLUSTER`，并指定参数 `instance_nodes` 等于 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 参数模板 ID。
    ///
    /// 使用自定义参数模板时传入自定义参数模板 ID；使用默认参数模板时传入 ID 无效，
    /// 需设置 `param_template_type`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_template_id: Option<i64>,
    /// 告警策略 ID 数组。腾讯云可观测平台 `DescribeAlarmPolicy` 接口返回的 `OriginId`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_policy_list: Option<Vec<i64>>,
    /// 实例节点数。
    ///
    /// 对于 RO 和单节点实例，该值默认为 `1`。如果需要购买三节点实例，请将该值设置为 `3`，或指定
    /// `backup_zone` 参数；当购买主实例，且未指定该参数和 `backup_zone` 参数时，该值默认是 `2`，
    /// 即购买双节点实例；如果需要购买四节点实例，请将该值设置为 `4`，或指定 `fourth_zone` 参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_nodes: Option<u64>,
    /// 实例 CPU 核数。
    ///
    /// 当内存规格存在多种 CPU 配置时（如 64000MB 内存对应 8 核/16 核/32 核），必须传入该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu: Option<u64>,
    /// 是否自动发起灾备同步功能，默认为 `0`。该参数仅对购买灾备实例生效。
    ///
    /// 可选值为：`0` - 不自动发起灾备同步；`1` - 自动发起灾备同步。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_sync_flag: Option<u64>,
    /// 金融围拢 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cage_id: Option<String>,
    /// 默认参数模板类型，默认值是 `HIGH_STABILITY`。
    ///
    /// 支持值包括：`HIGH_STABILITY` - 高稳定模板，`HIGH_PERFORMANCE` - 高性能模板。
    /// 如需使用云数据库 MySQL 默认参数模板，请设置该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_template_type: Option<String>,
    /// 告警策略名数组，例如：`["policy-uyoee9wg"]`。`alarm_policy_list` 不为空时该参数无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alarm_policy_id_list: Option<Vec<String>>,
    /// 是否只预检此次请求，默认为 `false`。
    ///
    /// `true`：发送检查请求，不会创建实例。检查项包括是否填写了必需参数，请求格式，业务限制等。
    /// 如果检查不通过，则返回对应错误码；如果检查通过，则返回 `RequestId`。
    /// `false`：发送正常请求，通过检查后直接创建实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 实例引擎类型，默认为 `InnoDB`，支持值包括：`InnoDB`、`RocksDB`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_type: Option<String>,
    /// 指定实例的 IP 列表。仅支持主实例指定，按实例顺序，不足则按未指定处理。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vips: Option<Vec<String>>,
    /// 云盘版实例的数据保护空间大小，单位 GB，设置范围 1 - 10。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_protect_volume: Option<u64>,
    /// 云盘版节点拓扑配置。
    ///
    /// 若购买的是云盘版实例，此参数为必填，需设置云盘版实例的 RW 和 RO 节点拓扑，
    /// RO 节点范围是 1 - 5 个，请至少设置 1 个 RO 节点。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_topology: Option<ClusterTopology>,
    /// 硬盘类型，单节点（云盘）或者云盘版实例可以指定此参数。
    ///
    /// `CLOUD_SSD` 表示 SSD 云硬盘，`CLOUD_HSSD` 表示增强型 SSD 云硬盘，`CLOUD_PREMIUM` 表示高性能云硬盘。
    /// 不同实例的硬盘类型所支持的地域略有不同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_type: Option<String>,
    /// CDC 集群 ID，非 CDC 场景无需指定该入参。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cdc_id: Option<String>,
    /// 集群类型：`cage` - 金融围拢，`cdc` - CDB ON CDC，`dedicate` - 独享集群。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_type: Option<String>,
    /// 是否对磁盘进行加密，仅云盘版实例支持该功能。指定为 `on` 表示开启加密，否则不加密。
    ///
    /// 购买只读实例、灾备实例、新克隆实例时该参数自动和主实例保持一致。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_encryption: Option<String>,
    /// 开启或关闭实例销毁保护。`on` - 开启，`off` - 关闭。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub destroy_protect: Option<String>,
    /// 备库 3 的可用区信息，默认为空，购买四节点主实例时可指定该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fourth_zone: Option<String>,
    /// 弹性扩容参数。如果不传，则不开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_strategy: Option<AutoStrategy>,
    /// 支持半同步自定义降级。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub semi_sync_auto_degrade: Option<bool>,
}

impl CreateDBInstanceHourRequest {
    /// 暴露 root 账号密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password.as_ref().map(|v| v.expose_secret())
    }
}

/// `CreateDBInstanceHour` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15865>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDBInstanceHourResponse {
    /// 短订单 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_ids: Vec<String>,
    /// 实例 ID 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_ids: Vec<String>,
}

/// `DescribeDBInstances` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15872>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBInstancesRequest {
    /// 项目 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub project_id: Option<i64>,
    /// 实例类型，可取值：`1` - 主实例，`2` - 灾备实例，`3` - 只读实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_types: Option<Vec<u64>>,
    /// 实例的内网 IP 地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vips: Option<Vec<String>>,
    /// 实例状态。
    ///
    /// 可取值：`0` - 创建中，`1` - 运行中，`4` - 正在进行隔离操作，`5` - 已隔离（可在回收站恢复开机）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<Vec<i64>>,
    /// 偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 单次请求返回的数量，默认值为 `20`，最大值为 `2000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 安全组 ID。当使用安全组 ID 为过滤条件时，需指定 `with_security_group` 参数为 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group_id: Option<String>,
    /// 付费类型，可取值：`0` - 包年包月，`1` - 小时计费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pay_types: Option<Vec<u64>>,
    /// 实例名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_names: Option<Vec<String>>,
    /// 实例任务状态。
    ///
    /// 可能取值：`0` - 没有任务，`1` - 升级中，`2` - 数据导入中，`3` - 开放 Slave 中，
    /// `4` - 外网访问开通中，`5` - 批量操作执行中，`6` - 回档中，`7` - 外网访问关闭中，
    /// `8` - 密码修改中，`9` - 实例名修改中，`10` - 重启中，`12` - 自建迁移中，`13` - 删除库表中，
    /// `14` - 灾备实例创建同步中，`15` - 升级待切换，`16` - 升级切换中，`17` - 升级切换完成，
    /// `19` - 参数设置待执行，`34` - 原地升级待执行。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_status: Option<Vec<i64>>,
    /// 实例数据库引擎版本，可能取值：`5.1`、`5.5`、`5.6` 和 `5.7`。官方示例中还包含 `8.0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_versions: Option<Vec<String>>,
    /// 私有网络的 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_ids: Option<Vec<i64>>,
    /// 可用区的 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_ids: Option<Vec<i64>>,
    /// 子网 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subnet_ids: Option<Vec<i64>>,
    /// 是否锁定标记，可选值：`0` - 不锁定，`1` - 锁定，默认为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cdb_errors: Option<Vec<i64>>,
    /// 返回结果集排序的字段。
    ///
    /// 目前支持：`instanceId`、`instanceName`、`createTime`、`deadlineTime`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_by: Option<String>,
    /// 返回结果集排序方式。`ASC` - 表示升序，`DESC` - 表示降序，默认为 `DESC`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_direction: Option<String>,
    /// 是否以安全组 ID 为过滤条件。`0` 表示否，`1` 表示是。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub with_security_group: Option<u64>,
    /// 是否包含独享集群详细信息，可取值：`0` - 不包含，`1` - 包含。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub with_ex_cluster: Option<u64>,
    /// 独享集群 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ex_cluster_id: Option<String>,
    /// 实例 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// 初始化标记，可取值：`0` - 未初始化，`1` - 初始化。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub init_flag: Option<i64>,
    /// 是否包含灾备关系对应的实例，可取值：`0` - 不包含，`1` - 包含。默认取值为 `1`。
    ///
    /// 如果拉取主实例，则灾备关系的数据在 `dr_info` 字段中；如果拉取灾备实例，则在 `master_info` 字段中。
    /// 灾备关系中只包含部分基本的数据，详细的数据需要自行调接口拉取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub with_dr: Option<u64>,
    /// 是否包含只读实例，可取值：`0` - 不包含，`1` - 包含。默认取值为 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub with_ro: Option<u64>,
    /// 是否包含主实例，可取值：`0` - 不包含，`1` - 包含。默认取值为 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub with_master: Option<u64>,
    /// 置放群组 ID 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_group_ids: Option<Vec<String>>,
    /// 以标签键为过滤条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_keys_for_search: Option<Vec<String>>,
    /// 金融围拢 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cage_ids: Option<Vec<String>>,
    /// 标签值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_values: Option<Vec<String>>,
    /// 私有网络字符型 vpcId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub unique_vpc_ids: Option<Vec<String>>,
    /// 私有网络字符型 subnetId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_subnet_ids: Option<Vec<String>>,
    /// 标签键值。请注意，创建中的实例无法查询到标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 数据库代理 IP。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_vips: Option<Vec<String>>,
    /// 数据库代理 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub proxy_ids: Option<Vec<String>>,
    /// 数据库引擎类型。可选值为：`InnoDB`、`RocksDB`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_types: Option<Vec<String>>,
    /// 是否获取云盘版实例节点信息，默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub query_cluster_info: Option<bool>,
}

/// `DescribeDBInstances` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15872>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBInstancesResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 实例详细信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<InstanceInfo>,
}

/// `UpgradeDBInstance` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15876>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpgradeDBInstanceRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 升级后的内存大小，单位：MB，请使用 `DescribeCdbZoneConfig` 接口获取可升级的内存规格。
    ///
    /// 如果进行迁移业务，请一定填写实例规格（CPU、内存），不然系统会默认以最小允许规格传参。
    pub memory: u64,
    /// 升级后的硬盘大小，单位：GB，请使用 `DescribeCdbZoneConfig` 接口获取可升级的硬盘范围。
    pub volume: u64,
    /// 数据复制方式。`0` - 异步复制，`1` - 半同步复制，`2` - 强同步复制。
    ///
    /// 升级主实例时可指定该参数，升级只读实例或者灾备实例时指定该参数无意义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protect_mode: Option<u64>,
    /// 部署模式，默认为 `0`。`0` - 单可用区部署，`1` - 多可用区部署。
    ///
    /// 升级主实例时可指定该参数，升级只读实例或者灾备实例时指定该参数无意义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_mode: Option<u64>,
    /// 备库 1 的可用区信息，默认和实例的 `Zone` 参数一致。
    ///
    /// 升级主实例为多可用区部署时可指定该参数，升级只读实例或者灾备实例时指定该参数无意义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub slave_zone: Option<String>,
    /// 主实例数据库引擎版本，支持值包括：`5.5`、`5.6`、`5.7`、`8.0`。
    ///
    /// 升级数据库版本请使用 `UpgradeDBInstanceEngineVersion` 接口。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub engine_version: Option<String>,
    /// 切换访问新实例的方式，默认为 `0`。`0` - 立刻切换，`1` - 时间窗切换。
    ///
    /// 当该值为 `1` 时，切换访问新实例的流程将会在时间窗内进行，
    /// 或者用户主动调用 `SwitchForUpgrade` 接口触发该流程。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub wait_switch: Option<u64>,
    /// 备库 2 的可用区信息，默认为空。
    ///
    /// 升级主实例时可指定该参数，升级只读实例或者灾备实例时指定该参数无意义。
    /// 如要将三节点降级至双节点，将该参数设置为空值即可实现。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_zone: Option<String>,
    /// 实例类型，默认为 `master`。
    ///
    /// 支持值包括：`master` - 表示主实例，`dr` - 表示灾备实例，`ro` - 表示只读实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_role: Option<String>,
    /// 实例隔离类型。
    ///
    /// 支持值包括：`UNIVERSAL` - 通用型实例，`EXCLUSIVE` - 独享型实例，`BASIC` - 基础版实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 升级后的实例 CPU 核数，如果不传将根据 `memory` 指定的内存值自动填充最小允许规格的 CPU 值。
    ///
    /// 如果进行迁移业务，请一定填写实例规格（CPU、内存），不然系统会默认以最小允许规格传参。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu: Option<u64>,
    /// 是否极速变配。`0` - 普通升级，`1` - 极速变配，`2` - 极速优先。
    ///
    /// 选择极速变配会根据资源状况校验是否可以进行极速变配，满足条件则进行极速变配，
    /// 不满足条件会返回报错信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fast_upgrade: Option<u64>,
    /// 延迟阈值。取值范围 1~10，默认值为 `10`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_delay_time: Option<u64>,
    /// 是否跨区迁移，默认值为 `0`。`0` - 普通迁移，`1` - 跨区迁移。
    ///
    /// 该值为 `1` 时支持变更实例主节点可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cross_cluster: Option<u64>,
    /// 主节点可用区，该值仅在跨区迁移时生效。仅支持同地域下的可用区进行迁移。
    ///
    /// 官方类型为字符串，示例值：`ap-guangzhou-1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone_id: Option<String>,
    /// 针对跨集群搬迁场景，选择同可用区 RO 的处理逻辑。
    ///
    /// `together` - 同可用区 RO 跟随主实例迁移至目标可用区（默认选项），
    /// `severally` - 同可用区 RO 保持原部署模式、不迁移至目标可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_trans_type: Option<String>,
    /// 云盘版节点拓扑配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_topology: Option<ClusterTopology>,
    /// 检查原地升级是否需要重启，`1` - 检查，`0` - 不检查。
    ///
    /// 如果值为 `1`，检查为原地升级需要重启，则会停止升级并进行返回提示；
    /// 如果为原地升级不重启，则正常执行升级流程。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub check_fast_upgrade_reboot: Option<u64>,
    /// 数据校验敏感度，非极速变配时使用此参数，默认为空。
    ///
    /// 敏感度根据当前实例规格计算迁移过程中的数据对比使用的 CPU 资源：
    ///
    /// - `high`：对应控制台中的高，数据库负载过高不建议使用
    /// - `normal`：对应控制台中的标准
    /// - `low`：对应控制台中的低
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub data_check_sensitive: Option<String>,
    /// 备库 3 的可用区信息，默认为空，购买四节点主实例时可指定该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fourth_zone: Option<String>,
    /// 支持半同步自定义降级。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub semi_sync_auto_degrade: Option<bool>,
}

/// `UpgradeDBInstance` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15876>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeDBInstanceResponse {
    /// 订单 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_ids: Vec<String>,
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
    /// 任务列表的任务 ID。
    pub job_id: Option<i64>,
}

/// `UpgradeDBInstanceEngineVersion` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15870>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpgradeDBInstanceEngineVersionRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 主实例数据库引擎版本，支持值包括：`5.6`、`5.7`、`8.0`。
    ///
    /// 不支持越级升级，升级后不支持降级。
    #[builder(into)]
    pub engine_version: String,
    /// 切换访问新实例的方式，默认为 `0`。`0` - 立刻切换，`1` - 时间窗切换。
    ///
    /// 当该值为 `1` 时，切换访问新实例的流程将会在时间窗内进行，
    /// 或者用户主动调用 `SwitchForUpgrade` 接口触发该流程。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub wait_switch: Option<u64>,
    /// 是否是内核子版本升级。`1` - 升级内核子版本；`0` - 升级数据库引擎版本。
    ///
    /// 无默认值，请指定要升级的版本类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub upgrade_subversion: Option<u64>,
    /// 延迟阈值。取值范围：1 - 10。
    ///
    /// 无默认值，不传此参数时，延迟阈值为 `0`，表示延迟阈值不做设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_delay_time: Option<u64>,
    /// 5.7 升级 8.0 是否忽略关键字错误，`1` 表示忽略，`0` 表示不忽略。
    ///
    /// 无默认值，不传此参数表示不做处理。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ignore_err_keyword: Option<u64>,
    /// 版本升级支持指定参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub param_list: Option<Vec<UpgradeEngineVersionParams>>,
}

/// `UpgradeDBInstanceEngineVersion` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15870>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpgradeDBInstanceEngineVersionResponse {
    /// 异步任务 ID，可使用 `DescribeAsyncRequestInfo` 接口获取其执行情况。
    pub async_request_id: Option<String>,
    /// 任务列表 ID。
    pub job_id: Option<i64>,
}

/// `DescribeDBPrice` 请求参数
///
/// 如需查询实例续费价格，填写 `instance_id` 和 `period` 即可。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/18566>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDBPriceRequest {
    /// 实例时长，单位：月，最小值 `1`，最大值为 `36`；查询按量计费价格时，该字段无效。
    pub period: u64,
    /// 可用区信息，格式如 `ap-guangzhou-2`。`instance_id` 为空时该参数为必填项。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 实例数量，默认值为 `1`，最小值 `1`，最大值为 `100`。`instance_id` 为空时该参数为必填项。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub goods_num: Option<u64>,
    /// 实例内存大小，单位：MB。`instance_id` 为空时该参数为必填项。
    ///
    /// 请使用 `DescribeCdbZoneConfig` 接口获取可售卖的实例内存大小范围。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub memory: Option<u64>,
    /// 实例硬盘大小，单位：GB。`instance_id` 为空时该参数为必填项。
    ///
    /// 请使用 `DescribeCdbZoneConfig` 接口获取可售卖的硬盘大小范围。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub volume: Option<u64>,
    /// 实例类型，默认为 `master`。`instance_id` 为空时该参数为必填项。
    ///
    /// 支持值包括：`master` - 表示主实例，`ro` - 表示只读实例，`dr` - 表示灾备实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_role: Option<String>,
    /// 付费类型，`PRE_PAID` - 包年包月，`HOUR_PAID` - 按量计费。`instance_id` 为空时该参数为必填项。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pay_type: Option<String>,
    /// 数据复制方式，默认为 `0`。`0` - 表示异步复制，`1` - 表示半同步复制，`2` - 表示强同步复制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protect_mode: Option<u64>,
    /// 实例隔离类型，默认值：`UNIVERSAL`。
    ///
    /// - `UNIVERSAL`：通用型实例
    /// - `EXCLUSIVE`：独享型实例
    /// - `CLOUD_NATIVE_CLUSTER`：云盘版标准型
    /// - `CLOUD_NATIVE_CLUSTER_EXCLUSIVE`：云盘版加强型
    /// - `CLOUD_NATIVE_CLUSTER_ULTRA`：云盘版旗舰型
    ///
    /// 如需查询单节点云盘版实例的价格，请设置此参数为 `CLOUD_NATIVE_CLUSTER`，
    /// 并且指定参数 `instance_nodes` 为 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 实例节点数。
    ///
    /// - 查询 RO 实例或者单节点实例价格时，此字段值为 `1`
    /// - 查询双节点实例价格时，此字段值为 `2`
    /// - 查询三节点实例价格时，此字段值为 `3`
    /// - 查询云盘版实例价格时，取值范围为 2 - 6，表示 1 个读写节点 +（取值数 - 1）个只读节点
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_nodes: Option<u64>,
    /// 询价实例的 CPU 核心数目，单位：核。当未指定该值时，将按照 `memory` 大小补全一个默认值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu: Option<u64>,
    /// 询价续费实例 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 按量计费阶梯，仅 `pay_type` 为 `HOUR_PAID` 时有效，支持值包括：`1`、`2`、`3`。
    ///
    /// 阶梯时长见：<https://cloud.tencent.com/document/product/236/18335>
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ladder: Option<u64>,
    /// 磁盘类型，查询云盘版、单节点云盘版实例价格可以指定该参数。默认值为 SSD 云硬盘。
    ///
    /// 支持值包括：`CLOUD_SSD` - SSD 云硬盘，`CLOUD_HSSD` - 增强型 SSD 云硬盘，
    /// `CLOUD_PREMIUM` - 高性能云硬盘。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_type: Option<String>,
}

/// `DescribeDBPrice` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/18566>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDBPriceResponse {
    /// 实例价格，单位：分。
    pub price: Option<i64>,
    /// 实例原价，单位：分。
    pub original_price: Option<i64>,
    /// 货币单位。`CNY` - 人民币，`USD` - 美元。
    pub currency: Option<String>,
}

/// `InquiryPriceUpgradeInstances` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32665>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InquiryPriceUpgradeInstancesRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv` 或者 `cdbro-c1nl9rpv`，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 升级后的内存大小，单位：MB，请使用 `DescribeCdbZoneConfig` 接口获取可升级的内存规格。
    pub memory: u64,
    /// 升级后的硬盘大小，单位：GB，请使用 `DescribeCdbZoneConfig` 接口获取可升级的硬盘范围。
    pub volume: u64,
    /// 升级后的核心数目，单位：核。当未指定该值时，将按照 `memory` 大小补全一个默认值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu: Option<u64>,
    /// 数据复制方式。`0` - 异步复制，`1` - 半同步复制，`2` - 强同步复制。
    ///
    /// 升级主实例时可指定该参数，升级只读实例或者灾备实例时指定该参数无意义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protect_mode: Option<u64>,
    /// 实例隔离类型，不指定则默认为通用型实例。
    ///
    /// 支持值包括：`UNIVERSAL` - 通用型实例，`EXCLUSIVE` - 独享型实例，`BASIC` - 基础版实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 实例节点数。
    ///
    /// 对于 RO 和基础版实例，该值默认为 `1`。如果需要询价三节点实例，请将该值设置为 `3`。
    /// 其余主实例该值默认为 `2`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_nodes: Option<u64>,
}

/// `InquiryPriceUpgradeInstances` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/32665>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InquiryPriceUpgradeInstancesResponse {
    /// 实例价格，单位：分（人民币）。
    pub price: Option<i64>,
    /// 实例原价，单位：分（人民币）。
    pub original_price: Option<i64>,
}
