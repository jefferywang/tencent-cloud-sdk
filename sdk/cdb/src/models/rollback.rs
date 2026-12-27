//! 回档相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{ClusterTopology, TagInfo};

/// 可回档时间范围
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackTimeRange {
    /// 实例可回档开始时间，时间格式：`2016-10-29 01:06:04`。
    pub begin: Option<String>,
    /// 实例可回档结束时间，时间格式：`2016-11-02 11:44:47`。
    pub end: Option<String>,
}

/// 实例可回档时间范围
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceRollbackRangeTime {
    /// 查询数据库错误码。
    ///
    /// `0` - 正常，`1600001` - 内部错误，`1600003` - 入参异常，`1600009` - 实例不存在，
    /// `1624001` - DB 访问异常。
    pub code: Option<i64>,
    /// 查询数据库错误信息。
    pub message: Option<String>,
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    pub instance_id: Option<String>,
    /// 可回档时间范围。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub times: Vec<RollbackTimeRange>,
}

/// 用于回档的数据库名
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackDBName {
    /// 回档前的原数据库名。
    #[builder(into)]
    pub database_name: String,
    /// 回档后的新数据库名。
    #[builder(into)]
    pub new_database_name: String,
}

/// 用于回档的数据库表名
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackTableName {
    /// 回档前的原数据库表名。
    #[builder(into)]
    pub table_name: String,
    /// 回档后的新数据库表名。
    #[builder(into)]
    pub new_table_name: String,
}

/// 用于回档的数据库表详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackTables {
    /// 数据库名。
    #[builder(into)]
    pub database: String,
    /// 数据库表详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub table: Vec<RollbackTableName>,
}

/// 用于回档的实例详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackInstancesInfo {
    /// 云数据库实例 ID。
    #[builder(into)]
    pub instance_id: String,
    /// 回档策略。
    ///
    /// - `table`：极速回档模式，仅导入所选中表级别的备份和 binlog，如有跨表操作，且关联表未被同时选中，
    ///   将会导致回档失败，该模式下参数 `databases` 必须为空
    /// - `db`：快速模式，仅导入所选中库级别的备份和 binlog，如有跨库操作，且关联库未被同时选中，
    ///   将会导致回档失败
    /// - `full`：普通回档模式，将导入整个实例的备份和 binlog，速度较慢
    #[builder(into)]
    pub strategy: String,
    /// 数据库回档时间，时间格式为：`yyyy-mm-dd hh:mm:ss`。
    #[builder(into)]
    pub rollback_time: String,
    /// 待回档的数据库信息，表示整库回档。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub databases: Option<Vec<RollbackDBName>>,
    /// 待回档的数据库表信息，表示按表回档。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tables: Option<Vec<RollbackTables>>,
}

/// 回档任务详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RollbackTask {
    /// 任务执行信息描述。
    pub info: Option<String>,
    /// 任务执行结果。
    ///
    /// 可能的取值：`INITIAL` - 初始化，`RUNNING` - 运行中，`SUCCESS` - 执行成功，`FAILED` - 执行失败，
    /// `KILLED` - 已终止，`REMOVED` - 已删除，`PAUSED` - 终止中。
    pub status: Option<String>,
    /// 任务执行进度。取值范围为 `[0, 100]`。
    pub progress: Option<u64>,
    /// 任务开始时间。
    pub start_time: Option<String>,
    /// 任务结束时间。
    pub end_time: Option<String>,
    /// 回档任务详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub detail: Vec<RollbackInstancesInfo>,
}

/// 克隆任务记录
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloneItem {
    /// 克隆任务的源实例 ID。
    pub src_instance_id: Option<String>,
    /// 克隆任务的新产生实例 ID。
    pub dst_instance_id: Option<String>,
    /// 克隆任务对应的任务列表 ID。
    pub clone_job_id: Option<i64>,
    /// 克隆实例使用的策略。`timepoint`：指定时间点回档，`backupset`：指定备份文件回档。
    pub rollback_strategy: Option<String>,
    /// 克隆实例回档的时间点。
    pub rollback_target_time: Option<String>,
    /// 任务开始时间。
    pub start_time: Option<String>,
    /// 任务结束时间。
    pub end_time: Option<String>,
    /// 任务状态，包括以下状态：`initial`、`running`、`wait_complete`、`success`、`failed`。
    pub task_status: Option<String>,
    /// 克隆实例所在地域 ID。
    pub new_region_id: Option<i64>,
    /// 源实例所在地域 ID。
    pub src_region_id: Option<i64>,
}

/// `DescribeRollbackRangeTime` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/18726>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRollbackRangeTimeRequest {
    /// 实例 ID 列表，单个实例 ID 的格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_ids: Vec<String>,
    /// 克隆实例与源实例是否在异地可用区，是：`true`，否：`false`。官方类型为字符串。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_remote_zone: Option<String>,
    /// 克隆实例与源实例不在同一地域时需填写克隆实例所在地域，例：`ap-guangzhou`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_region: Option<String>,
}

/// `DescribeRollbackRangeTime` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/18726>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRollbackRangeTimeResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 返回的参数信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<InstanceRollbackRangeTime>,
}

/// `DescribeRollbackTaskDetail` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/44047>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRollbackTaskDetailRequest {
    /// 实例 ID。与云数据库控制台页面中显示的实例 ID 相同，可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 异步任务 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub async_request_id: Option<String>,
    /// 分页参数，每次请求返回的记录数。默认值为 `20`，建议最大取值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页偏移量。默认为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeRollbackTaskDetail` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/44047>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRollbackTaskDetailResponse {
    /// 符合条件的记录总数。
    pub total_count: Option<u64>,
    /// 回档任务详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<RollbackTask>,
}

/// `StartBatchRollback` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/18725>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StartBatchRollbackRequest {
    /// 用于回档的实例详情信息。
    #[builder(into)]
    pub instances: Vec<RollbackInstancesInfo>,
}

/// `StartBatchRollback` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/18725>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StartBatchRollbackResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}

/// `StopRollback` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/50422>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct StopRollbackRequest {
    /// 撤销回档任务对应的实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
}

/// `StopRollback` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/50422>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct StopRollbackResponse {
    /// 执行请求的异步任务 ID。
    pub async_request_id: Option<String>,
}

/// `DescribeCloneList` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/50423>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCloneListRequest {
    /// 查询指定源实例的克隆任务列表。可通过 `DescribeDBInstances` 接口获取实例 ID。
    #[builder(into)]
    pub instance_id: String,
    /// 分页查询时的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询时的每页条目数，默认值为 `20`，建议最大取值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeCloneList` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/50423>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCloneListResponse {
    /// 满足条件的条目数。
    pub total_count: Option<u64>,
    /// 克隆任务列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<CloneItem>,
}

/// `CreateCloneInstance` 请求参数
///
/// `specified_rollback_time` 和 `specified_backup_id` 需要二选一进行设置。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/50424>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCloneInstanceRequest {
    /// 克隆源实例 ID。可通过 `DescribeDBInstances` 接口获取。
    #[builder(into)]
    pub instance_id: String,
    /// 如果需要克隆实例回档到指定时间，则指定该值。时间格式为：`yyyy-mm-dd hh:mm:ss`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub specified_rollback_time: Option<String>,
    /// 如果需要克隆实例回档到指定备份集，则指定该值为备份文件的 ID，可通过 `DescribeBackups` 接口获取。
    ///
    /// 如果是克隆双节点、三节点、四节点实例，备份文件为物理备份；
    /// 如果是克隆单节点、云盘版实例，备份文件为快照备份。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub specified_backup_id: Option<i64>,
    /// 私有网络 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_vpc_id: Option<String>,
    /// 私有网络下的子网 ID，如果设置了 `uniq_vpc_id`，则该参数必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub uniq_subnet_id: Option<String>,
    /// 实例内存大小，单位：MB，需要不低于克隆源实例，默认和源实例相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub memory: Option<u64>,
    /// 实例硬盘大小，单位：GB，需要不低于克隆源实例，默认和源实例相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub volume: Option<u64>,
    /// 新产生的克隆实例名称。支持输入最大 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// 安全组参数，可使用 `DescribeProjectSecurityGroups` 接口查询某个项目的安全组详情。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub security_group: Option<Vec<String>>,
    /// 实例标签信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_tags: Option<Vec<TagInfo>>,
    /// 实例 CPU 核数，需要不低于克隆源实例，默认和源实例相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cpu: Option<u64>,
    /// 数据复制方式，默认为 `0`。`0` - 表示异步复制，`1` - 表示半同步复制，`2` - 表示强同步复制。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub protect_mode: Option<u64>,
    /// 多可用区域，默认为 `0`。`0` - 表示单可用区，`1` - 表示多可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_mode: Option<u64>,
    /// 新产生的克隆实例备库 1 的可用区信息，默认同源实例 `Zone` 的值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub slave_zone: Option<String>,
    /// 备库 2 的可用区信息，默认为空，克隆强同步主实例时可指定该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_zone: Option<String>,
    /// 克隆实例类型，不指定则默认为通用型。
    ///
    /// 支持值包括：`UNIVERSAL` - 通用型实例，`EXCLUSIVE` - 独享型实例，
    /// `CLOUD_NATIVE_CLUSTER` - 云盘版标准型，`CLOUD_NATIVE_CLUSTER_EXCLUSIVE` - 云盘版加强型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub device_type: Option<String>,
    /// 新克隆实例节点数，默认克隆出双节点实例。
    ///
    /// 如果需要克隆出三节点实例，请将该值设置为 `3`，或指定 `backup_zone` 参数；
    /// 如果需要克隆出双节点实例，请将该值设置为 `2`；
    /// 如果需要克隆出四节点实例，请将该值设置为 `4`，或指定 `fourth_zone` 参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_nodes: Option<u64>,
    /// 置放群组 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deploy_group_id: Option<String>,
    /// 是否只预检此次请求，默认为 `false`。
    ///
    /// `true`：发送检查请求，不会创建实例。检查项包括是否填写了必需参数，请求格式，业务限制等。
    /// 如果检查不通过，则返回对应错误码；如果检查通过，则返回 `RequestId`。
    /// `false`：发送正常请求，通过检查后直接创建实例。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dry_run: Option<bool>,
    /// 金融围拢 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cage_id: Option<String>,
    /// 项目 ID，默认项目 ID 为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub project_id: Option<u64>,
    /// 付费类型，`PRE_PAID`：包年包月，`USED_PAID`：按量计费。默认为按量计费。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pay_type: Option<String>,
    /// 实例时长，`pay_type` 为 `PRE_PAID` 时必传，单位：月。
    ///
    /// 可选值包括 `[1,2,3,4,5,6,7,8,9,10,11,12,24,36]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub period: Option<u64>,
    /// 云盘版节点拓扑配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cluster_topology: Option<ClusterTopology>,
    /// 原实例所在地域名，当传入异地备份时为必选项，例：`ap-guangzhou`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub src_region: Option<String>,
    /// 异地数据备份 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub specified_sub_backup_id: Option<i64>,
    /// 新产生的克隆实例主库的可用区信息，默认同源实例 `Zone` 的值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 备库 3 的可用区信息，默认为空，购买四节点主实例时可指定该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub fourth_zone: Option<String>,
    /// 是否使用最新小版本号进行克隆。`1`：是，`0`：否。
    ///
    /// 默认值为 `0`，即默认和源实例的小版本号对齐。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub use_latest_minor_version: Option<u64>,
    /// 支持半同步自定义降级。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub semi_sync_auto_degrade: Option<bool>,
}

/// `CreateCloneInstance` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/50424>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCloneInstanceResponse {
    /// 异步任务的请求 ID，可使用此 ID 查询异步任务的执行结果。
    pub async_request_id: Option<String>,
}
