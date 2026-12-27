//! 备份相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

/// 创建备份时，指定需要备份的库表信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct BackupItem {
    /// 需要备份的库名。
    #[builder(into)]
    pub db: String,
    /// 需要备份的表名。
    ///
    /// 如果传该参数，表示备份该库中的指定表；如果不传该参数则备份该 db 库。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub table: Option<String>,
}

/// 备份文件限制下载来源 VPC 设置项
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BackupLimitVpcItem {
    /// 限制下载来源的地域。目前仅支持当前地域。
    #[builder(into)]
    pub region: String,
    /// 限制下载的 vpc 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub vpc_list: Vec<String>,
}

/// 实例备份统计项
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BackupSummaryItem {
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 该实例自动数据备份的个数。
    pub auto_backup_count: Option<u64>,
    /// 该实例自动数据备份的容量。
    pub auto_backup_volume: Option<u64>,
    /// 该实例手动数据备份的个数。
    pub manual_backup_count: Option<u64>,
    /// 该实例手动数据备份的容量。
    pub manual_backup_volume: Option<u64>,
    /// 该实例总的数据备份（包含自动备份和手动备份）个数。
    pub data_backup_count: Option<u64>,
    /// 该实例总的数据备份容量。
    pub data_backup_volume: Option<u64>,
    /// 该实例日志备份的个数。
    pub binlog_backup_count: Option<u64>,
    /// 该实例日志备份的容量。
    pub binlog_backup_volume: Option<u64>,
    /// 该实例的总备份（包含数据备份和日志备份）占用容量。
    pub backup_volume: Option<u64>,
}

/// 本地 binlog 保留配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LocalBinlogConfig {
    /// 本地 binlog 保留时长，可取值范围：`[6,168]`。
    pub save_hours: Option<u64>,
    /// 本地 binlog 空间使用率，可取值范围：`[30,50]`。
    pub max_usage: Option<u64>,
}

/// 本地 binlog 保留策略默认配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LocalBinlogConfigDefault {
    /// 本地 binlog 保留时长，可取值范围：`[6,168]`。
    pub save_hours: Option<u64>,
    /// 本地 binlog 空间使用率，可取值范围：`[30,50]`。
    pub max_usage: Option<u64>,
}

/// 慢查询日志详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SlowLogInfo {
    /// 备份文件名。
    pub name: Option<String>,
    /// 备份文件大小，单位：Byte。
    pub size: Option<u64>,
    /// 备份快照时间，时间格式：`2016-03-17`。
    pub date: Option<String>,
    /// 内网下载地址。
    pub intranet_url: Option<String>,
    /// 外网下载地址。
    pub internet_url: Option<String>,
    /// 日志具体类型，可能的值：`slowlog` - 慢日志。
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
}

/// 异地备份信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RemoteBackupInfo {
    /// 异地备份子任务的 ID。
    pub sub_backup_id: Option<i64>,
    /// 异地备份所在地域。
    pub region: Option<String>,
    /// 备份任务状态。`SUCCESS`：备份成功，`FAILED`：备份失败，`RUNNING`：备份进行中。
    pub status: Option<String>,
    /// 异地备份任务的开始时间。
    pub start_time: Option<String>,
    /// 异地备份任务的结束时间。
    pub finish_time: Option<String>,
    /// 下载地址。
    pub url: Option<String>,
}

/// 备份详细信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BackupInfo {
    /// 备份文件名。
    pub name: Option<String>,
    /// 备份文件大小，单位：Byte。
    pub size: Option<u64>,
    /// 备份快照时间，时间格式：`2016-03-17 02:10:37`。
    pub date: Option<String>,
    /// 内网下载地址。
    pub intranet_url: Option<String>,
    /// 外网下载地址。
    pub internet_url: Option<String>,
    /// 日志具体类型。`logical`：逻辑冷备，`physical`：物理冷备。
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    /// 备份子任务的 ID，删除备份文件时使用。
    pub backup_id: Option<i64>,
    /// 备份任务状态。`SUCCESS`：备份成功，`FAILED`：备份失败，`RUNNING`：备份进行中。
    pub status: Option<String>,
    /// 备份任务的完成时间。
    pub finish_time: Option<String>,
    /// 备份的创建者。`SYSTEM` - 系统创建，Uin - 发起者 Uin 值。
    ///
    /// 官方说明：该值将废弃，不建议使用。
    pub creator: Option<String>,
    /// 备份任务的开始时间。
    pub start_time: Option<String>,
    /// 备份方法。`full`：全量备份，`partial`：部分备份。
    pub method: Option<String>,
    /// 备份方式。`manual`：手动备份，`automatic`：自动备份。
    pub way: Option<String>,
    /// 手动备份别名。
    pub manual_backup_name: Option<String>,
    /// 备份保留类型，`save_mode_regular` - 常规保存备份，`save_mode_period` - 定期保存备份。
    pub save_mode: Option<String>,
    /// 本地备份所在地域。
    pub region: Option<String>,
    /// 异地备份详细信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub remote_info: Vec<RemoteBackupInfo>,
    /// 存储方式，`0` - 常规存储，`1` - 归档存储，`2` - 标准存储，默认为 `0`。
    pub cos_storage_type: Option<u64>,
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    pub instance_id: Option<String>,
    /// 备份完成进度。
    pub progress: Option<u64>,
    /// 备份文件是否加密，`on` - 加密，`off` - 未加密。
    pub encryption_flag: Option<String>,
    /// 备份 GTID 点位。
    #[serde(rename = "ExecutedGTIDSet")]
    pub executed_gtid_set: Option<String>,
    /// 备份文件 MD5 值。
    #[serde(rename = "MD5")]
    pub md5: Option<String>,
}

/// 通用时间窗
///
/// 每个时间窗的格式如：`02:00-06:00`。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CommonTimeWindow {
    /// 周一的时间窗，格式如：`02:00-06:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub monday: Option<String>,
    /// 周二的时间窗，格式如：`02:00-06:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tuesday: Option<String>,
    /// 周三的时间窗，格式如：`02:00-06:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub wednesday: Option<String>,
    /// 周四的时间窗，格式如：`02:00-06:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub thursday: Option<String>,
    /// 周五的时间窗，格式如：`02:00-06:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub friday: Option<String>,
    /// 周六的时间窗，格式如：`02:00-06:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub saturday: Option<String>,
    /// 周日的时间窗，格式如：`02:00-06:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sunday: Option<String>,
    /// 常规备份保留策略，`weekly` - 按周备份，`monthly` - 按月备份，默认为 `weekly`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_period_strategy: Option<String>,
    /// 如果设置为按月备份，需填入每月具体备份日期，相邻备份天数不得超过两天。
    ///
    /// 例：`[1,4,7,9,11,14,17,19,22,25,28,30,31]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub days: Option<Vec<u64>>,
    /// 月度备份时间窗，`backup_period_strategy` 为 `monthly` 时必填。格式如：`02:00-06:00`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_period_time: Option<String>,
}

/// 二进制日志信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BinlogInfo {
    /// binlog 日志备份文件名。
    pub name: Option<String>,
    /// 备份文件大小，单位：Byte。
    pub size: Option<u64>,
    /// 文件存储时间，时间格式：`2016-03-17 02:10:37`。
    pub date: Option<String>,
    /// 下载地址。此下载地址和 `internet_url` 的下载地址一样。
    pub intranet_url: Option<String>,
    /// 下载地址。此下载地址和 `intranet_url` 的下载地址一样。
    pub internet_url: Option<String>,
    /// 日志具体类型，可能的值有：`binlog` - 二进制日志。
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    /// binlog 文件起始时间。
    pub binlog_start_time: Option<String>,
    /// binlog 文件截止时间。
    pub binlog_finish_time: Option<String>,
    /// 本地 binlog 文件所在地域。
    pub region: Option<String>,
    /// 备份任务状态。`SUCCESS`：备份成功，`FAILED`：备份失败，`RUNNING`：备份进行中。
    pub status: Option<String>,
    /// binlog 异地备份详细信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub remote_info: Vec<RemoteBackupInfo>,
    /// 存储方式，`0` - 常规存储，`1` - 归档存储，`2` - 标准存储，默认为 `0`。
    pub cos_storage_type: Option<u64>,
    /// 备份完成进度。
    pub progress: Option<u64>,
}

/// `CreateBackup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15844>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateBackupRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 目标备份方法，可选的值：`logical` - 逻辑冷备，`physical` - 物理冷备，`snapshot` - 快照备份。
    /// 基础版实例仅支持快照备份。
    #[builder(into)]
    pub backup_method: String,
    /// 需要备份的库表信息，如果不设置该参数，则默认整实例备份。
    ///
    /// 在 `backup_method` 为 `logical` 逻辑备份中才可设置该参数。指定的库表必须存在，否则可能导致备份失败。
    /// 例：备份 db1 库的 tb1、tb2 表和 db2 库，则设置为
    /// `[{"Db": "db1", "Table": "tb1"}, {"Db": "db1", "Table": "tb2"}, {"Db": "db2"}]`。
    #[serde(rename = "BackupDBTableList", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_db_table_list: Option<Vec<BackupItem>>,
    /// 手动备份别名，输入长度请在 60 个字符内。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub manual_backup_name: Option<String>,
    /// 是否需要加密物理备份，可选值为：`on` - 是，`off` - 否。
    ///
    /// 当 `backup_method` 为 `physical` 时，该值才有意义。不指定则使用实例备份默认加密策略，
    /// 即通过 `DescribeBackupEncryptionStatus` 接口查询出的实例当前加密策略。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encryption_flag: Option<String>,
}

/// `CreateBackup` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15844>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateBackupResponse {
    /// 备份任务 ID。
    pub backup_id: Option<i64>,
}

/// `DeleteBackup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15841>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteBackupRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 备份任务 ID。可通过 `DescribeBackups` 接口获取。
    pub backup_id: i64,
}

/// `DescribeBackupDownloadRestriction` 请求参数
///
/// 官方接口无业务入参。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/63891>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBackupDownloadRestrictionRequest {}

/// `DescribeBackupDownloadRestriction` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/63891>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBackupDownloadRestrictionResponse {
    /// 限制类型。
    ///
    /// - `NoLimit`：不限制，内外网都可以下载
    /// - `LimitOnlyIntranet`：仅内网可下载
    /// - `Customize`：用户自定义 vpc:ip 可下载
    ///
    /// 只有该值为 `Customize` 时，`limit_vpc` 和 `limit_ip` 才有意义。
    pub limit_type: Option<String>,
    /// 该参数仅支持 `In`，表示 `limit_vpc` 指定的 vpc 可以下载。
    pub vpc_comparison_symbol: Option<String>,
    /// `In`：指定的 ip 可以下载；`NotIn`：指定的 ip 不可以下载。
    pub ip_comparison_symbol: Option<String>,
    /// 限制下载的 vpc 设置。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub limit_vpc: Vec<BackupLimitVpcItem>,
    /// 限制下载的 ip 设置。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub limit_ip: Vec<String>,
}

/// `DescribeBackupOverview` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/41229>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBackupOverviewRequest {
    /// 需要查询备份概览的云数据库产品类型。
    ///
    /// 可取值为：`mysql` 指双节点/三节点的高可用实例，`mysql-basic` 指单节点（云盘）实例，
    /// `mysql-cluster` 指云盘版实例。
    #[builder(into)]
    pub product: String,
}

/// `DescribeBackupOverview` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/41229>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBackupOverviewResponse {
    /// 用户在当前地域备份的总个数（包含数据备份和日志备份）。
    pub backup_count: Option<u64>,
    /// 用户在当前地域备份的总容量。
    pub backup_volume: Option<u64>,
    /// 用户在当前地域备份的计费容量，即超出赠送容量的部分。
    pub billing_volume: Option<u64>,
    /// 用户在当前地域获得的赠送备份容量。
    pub free_volume: Option<u64>,
    /// 用户在当前地域的异地备份总容量。
    pub remote_backup_volume: Option<u64>,
    /// 归档备份容量，包含数据备份以及日志备份。
    pub backup_archive_volume: Option<u64>,
    /// 标准存储备份容量，包含数据备份以及日志备份。
    pub backup_standby_volume: Option<u64>,
}

/// `DescribeBackupSummaries` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/41228>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBackupSummariesRequest {
    /// 需要查询备份实时统计的云数据库产品类型。
    ///
    /// 可取值为：`mysql` 指双节点/三节点的高可用实例，`mysql-basic` 指单节点（云盘）实例，
    /// `mysql-cluster` 指云盘版实例。
    #[builder(into)]
    pub product: String,
    /// 分页查询数据的偏移量，默认为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页查询数据的条目限制，默认值为 `20`。最小值为 `1`，最大值为 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 指定按某一项排序，默认按照 `BackupVolume` 排序。
    ///
    /// 可选值包括：`BackupVolume`：备份容量，`DataBackupVolume`：数据备份容量，
    /// `BinlogBackupVolume`：日志备份容量，`AutoBackupVolume`：自动备份容量，
    /// `ManualBackupVolume`：手动备份容量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_by: Option<String>,
    /// 指定排序方向，可选值包括：`ASC`：正序，`DESC`：逆序。默认值为 `ASC`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub order_direction: Option<String>,
}

/// `DescribeBackupSummaries` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/41228>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBackupSummariesResponse {
    /// 实例备份统计条目。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<BackupSummaryItem>,
    /// 实例备份统计总条目数。
    pub total_count: Option<u64>,
}

/// `DescribeBinlogBackupOverview` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/41227>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBinlogBackupOverviewRequest {
    /// 需要查询日志备份概览的云数据库产品类型。
    ///
    /// 可取值为：`mysql` 指双节点/三节点的高可用实例，`mysql-basic` 指单节点（云盘）实例，
    /// `mysql-cluster` 指云盘版实例。
    #[builder(into)]
    pub product: String,
}

/// `DescribeBinlogBackupOverview` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/41227>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBinlogBackupOverviewResponse {
    /// 总的日志备份容量，包含异地日志备份（单位为字节）。
    pub binlog_backup_volume: Option<u64>,
    /// 总的日志备份个数，包含异地日志备份。
    pub binlog_backup_count: Option<u64>,
    /// 异地日志备份容量（单位为字节）。
    pub remote_binlog_volume: Option<u64>,
    /// 异地日志备份个数。
    pub remote_binlog_count: Option<u64>,
    /// 归档日志备份容量（单位为字节）。
    pub binlog_archive_volume: Option<u64>,
    /// 归档日志备份个数。
    pub binlog_archive_count: Option<u64>,
    /// 标准存储日志备份容量（单位为字节）。
    pub binlog_standby_volume: Option<u64>,
    /// 标准存储日志备份个数。
    pub binlog_standby_count: Option<u64>,
}

/// `DescribeDataBackupOverview` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/41226>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDataBackupOverviewRequest {
    /// 需要查询数据备份概览的云数据库产品类型。
    ///
    /// 可取值为：`mysql` 指双节点/三节点的高可用实例，`mysql-basic` 指单节点（云盘）实例，
    /// `mysql-cluster` 指云盘版实例。
    #[builder(into)]
    pub product: String,
}

/// `DescribeDataBackupOverview` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/41226>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDataBackupOverviewResponse {
    /// 当前地域的数据备份总容量（包含自动备份和手动备份，单位为字节）。
    pub data_backup_volume: Option<u64>,
    /// 当前地域的数据备份总个数。
    pub data_backup_count: Option<u64>,
    /// 当前地域的自动备份总容量。
    pub auto_backup_volume: Option<u64>,
    /// 当前地域的自动备份总个数。
    pub auto_backup_count: Option<u64>,
    /// 当前地域的手动备份总容量。
    pub manual_backup_volume: Option<u64>,
    /// 当前地域的手动备份总个数。
    pub manual_backup_count: Option<u64>,
    /// 异地备份总容量。
    pub remote_backup_volume: Option<u64>,
    /// 异地备份总个数。
    pub remote_backup_count: Option<u64>,
    /// 当前地域归档备份总容量。
    pub data_backup_archive_volume: Option<u64>,
    /// 当前地域归档备份总个数。
    pub data_backup_archive_count: Option<u64>,
    /// 当前地域标准存储备份总容量。
    pub data_backup_standby_volume: Option<u64>,
    /// 当前地域标准存储备份总个数。
    pub data_backup_standby_count: Option<u64>,
}

/// `DescribeLocalBinlogConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68174>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeLocalBinlogConfigRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeLocalBinlogConfig` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68174>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeLocalBinlogConfigResponse {
    /// 实例 binlog 保留策略。
    pub local_binlog_config: Option<LocalBinlogConfig>,
    /// 该地域默认 binlog 保留策略。
    pub local_binlog_config_default: Option<LocalBinlogConfigDefault>,
}

/// `DescribeRemoteBackupConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/84375>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRemoteBackupConfigRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeRemoteBackupConfig` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/84375>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRemoteBackupConfigResponse {
    /// 异地备份保留时间，单位为天。
    pub expire_days: Option<u64>,
    /// 异地数据备份开关，`off` - 关闭异地备份，`on` - 开启异地备份。
    pub remote_backup_save: Option<String>,
    /// 异地日志备份开关，`off` - 关闭异地备份，`on` - 开启异地备份。
    ///
    /// 只有在 `remote_backup_save` 为 `on` 时，该参数才可设置为 `on`。
    pub remote_binlog_save: Option<String>,
    /// 用户已设置异地备份地域列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub remote_region: Vec<String>,
    /// 用户可设置异地备份地域列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub region_list: Vec<String>,
}

/// `DescribeSlowLogs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15845>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSlowLogsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 偏移量，默认值为 `0`，最小值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页大小，默认值为 `20`，最小值为 `1`，最大值为 `1000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeSlowLogs` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15845>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSlowLogsResponse {
    /// 符合查询条件的慢查询日志总数。
    pub total_count: Option<u64>,
    /// 符合查询条件的慢查询日志详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<SlowLogInfo>,
}

/// `ModifyBackupDownloadRestriction` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/63890>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyBackupDownloadRestrictionRequest {
    /// 限制类型。
    ///
    /// - `NoLimit`：不限制，内外网都可以下载
    /// - `LimitOnlyIntranet`：仅内网可下载
    /// - `Customize`：用户自定义 vpc:ip 可下载
    ///
    /// 只有该值为 `Customize` 时，才可以设置 `limit_vpc` 和 `limit_ip`。
    #[builder(into)]
    pub limit_type: String,
    /// 该参数仅支持 `In`，表示 `limit_vpc` 指定的 vpc 可以下载。默认为 `In`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_comparison_symbol: Option<String>,
    /// `In`：指定的 ip 可以下载；`NotIn`：指定的 ip 不可以下载。默认为 `In`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ip_comparison_symbol: Option<String>,
    /// 限制下载的 vpc 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit_vpc: Option<Vec<BackupLimitVpcItem>>,
    /// 限制下载的 ip 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit_ip: Option<Vec<String>>,
}

/// `ModifyLocalBinlogConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/68173>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyLocalBinlogConfigRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 本地 binlog 保留时长（小时），默认均为 `120`。不同实例的可取值如下：
    ///
    /// - 云盘版实例、双节点实例、三节点实例：6 - 168
    /// - 灾备实例：120 - 168
    /// - 单节点云盘实例：0 - 168
    /// - 双节点、三节点实例下有灾备实例，或者要为其添加灾备实例时，为避免同步异常，
    ///   该主实例的保留时长不能低于 120 小时，范围是：120 - 168
    pub save_hours: u64,
    /// 本地 binlog 空间使用率，可取值范围：`[30,50]`。
    pub max_usage: u64,
}

/// `ModifyRemoteBackupConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/84374>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRemoteBackupConfigRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 异地数据备份开关，`off` - 关闭异地备份，`on` - 开启异地备份。
    #[builder(into)]
    pub remote_backup_save: String,
    /// 异地日志备份开关，`off` - 关闭异地备份，`on` - 开启异地备份。
    ///
    /// 只有在 `remote_backup_save` 为 `on` 时，该参数才可设置为 `on`。
    #[builder(into)]
    pub remote_binlog_save: String,
    /// 用户设置异地备份地域列表。
    #[builder(into)]
    pub remote_region: Vec<String>,
    /// 异地备份保留时间，单位为天。
    pub expire_days: u64,
}

/// `DescribeBackups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15842>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBackupsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 偏移量，最小值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页大小，默认值为 `20`，最小值为 `1`，最大值为 `1000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 备份开始时间，筛选大于等于此值，时间格式：`2016-03-17 02:10:37`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub min_start_time: Option<String>,
    /// 备份开始时间，筛选小于等于此值，时间格式：`2016-03-17 02:10:37`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_start_time: Option<String>,
}

/// `DescribeBackups` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15842>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBackupsResponse {
    /// 符合查询条件的实例总数。
    pub total_count: Option<u64>,
    /// 符合查询条件的备份信息详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<BackupInfo>,
}

/// `DescribeBackupConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15837>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBackupConfigRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeBackupConfig` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15837>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBackupConfigResponse {
    /// 备份文件保留时间，单位为天。
    pub backup_expire_days: Option<u64>,
    /// 备份方式，可能的值为：`physical` - 物理备份，`logical` - 逻辑备份。
    pub backup_method: Option<String>,
    /// Binlog 文件保留时间，单位为天。
    pub binlog_expire_days: Option<u64>,
    /// 实例自动备份的时间窗。
    pub backup_time_window: Option<CommonTimeWindow>,
    /// 定期保留开关，`off` - 不开启定期保留策略，`on` - 开启定期保留策略，默认为 `off`。
    pub enable_backup_period_save: Option<String>,
    /// 定期保留最长天数，最小值：`90`，最大值：`3650`，默认值：`1080`。
    pub backup_period_save_days: Option<u64>,
    /// 定期保留策略周期，可取值：`weekly` - 周，`monthly` - 月，`quarterly` - 季度，`yearly` - 年，
    /// 默认为 `monthly`。
    pub backup_period_save_interval: Option<String>,
    /// 定期保留的备份数量，最小值为 `1`，最大值不超过定期保留策略周期内常规备份个数，默认值为 `1`。
    pub backup_period_save_count: Option<u64>,
    /// 定期保留策略周期起始日期，格式：`YYYY-MM-dd HH:mm:ss`。
    pub start_backup_period_save_date: Option<String>,
    /// 是否开启数据备份归档策略，`off` - 关闭，`on` - 打开，默认为 `off`。
    pub enable_backup_archive: Option<String>,
    /// 数据备份归档起始天数，数据备份达到归档起始天数时进行归档，最小为 180 天，不得大于数据备份保留天数。
    pub backup_archive_days: Option<u64>,
    /// 是否开启日志备份归档策略，`off` - 关闭，`on` - 打开，默认为 `off`。
    pub enable_binlog_archive: Option<String>,
    /// 日志备份归档起始天数，日志备份达到归档起始天数时进行归档，最小为 180 天，不得大于日志备份保留天数。
    pub binlog_archive_days: Option<u64>,
    /// 是否开启数据备份标准存储策略，`off` - 关闭，`on` - 打开，默认为 `off`。
    pub enable_backup_standby: Option<String>,
    /// 数据备份标准存储起始天数，数据备份达到标准存储起始天数时进行转换。
    ///
    /// 最小为 30 天，不得大于数据备份保留天数。如果开启备份归档，不得大于等于备份归档天数。
    pub backup_standby_days: Option<u64>,
    /// 是否开启日志备份标准存储策略，`off` - 关闭，`on` - 打开，默认为 `off`。
    pub enable_binlog_standby: Option<String>,
    /// 日志备份标准存储起始天数，日志备份达到标准存储起始天数时进行转换。
    ///
    /// 最小为 30 天，不得大于日志备份保留天数。如果开启备份归档，不得大于等于备份归档天数。
    pub binlog_standby_days: Option<u64>,
}

/// `DescribeBackupDecryptionKey` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/91083>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBackupDecryptionKeyRequest {
    /// 实例 ID，格式如：`cdb-fybaegd8`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 实例的备份 ID，可通过 `DescribeBackups` 接口查询备份的 ID。
    pub backup_id: i64,
    /// 备份类型。`data` - 数据备份，`binlog` - 日志备份，默认为 `data`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_type: Option<String>,
}

/// `DescribeBackupDecryptionKey` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/91083>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBackupDecryptionKeyResponse {
    /// 备份文件解密密钥。`Debug` 输出已脱敏，明文通过 [`Self::decryption_key`] 获取。
    #[serde(
        serialize_with = "tencent_cloud_common::serialize_option_secret",
        skip_serializing_if = "Option::is_none"
    )]
    pub decryption_key: Option<SecretString>,
}

impl DescribeBackupDecryptionKeyResponse {
    /// 返回备份文件解密密钥的明文。
    pub fn decryption_key(&self) -> Option<&str> {
        self.decryption_key.as_ref().map(|v| v.expose_secret())
    }
}

/// `DescribeBackupEncryptionStatus` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/86508>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBackupEncryptionStatusRequest {
    /// 实例 ID，格式如：`cdb-XXXX`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
}

/// `DescribeBackupEncryptionStatus` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/86508>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBackupEncryptionStatusResponse {
    /// 实例是否开启了物理备份加密。可能的值有 `on`、`off`。
    pub encryption_status: Option<String>,
}

/// `DescribeBinlogs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15843>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeBinlogsRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 偏移量，最小值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页大小，默认值为 `20`，最小值为 `1`，最大值为 `1000`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// binlog 最早开始时间，时间格式：`2016-03-17 02:10:37`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub min_start_time: Option<String>,
    /// binlog 最晚开始时间，时间格式：`2016-03-17 02:10:37`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_start_time: Option<String>,
    /// 返回 binlog 列表是否包含 `min_start_time` 起始节点，默认为否。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contains_min_start_time: Option<bool>,
}

/// `DescribeBinlogs` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15843>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeBinlogsResponse {
    /// 符合查询条件的日志文件总数。
    pub total_count: Option<u64>,
    /// 符合查询条件的二进制日志文件详情。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub items: Vec<BinlogInfo>,
}

/// `ModifyBackupConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15839>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyBackupConfigRequest {
    /// 实例 ID，格式如：`cdb-c1nl9rpv`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 数据备份文件的保留时间，单位为天。
    ///
    /// 双节点、三节点、云盘版可以保留 7 天 - 1830 天；单节点（云盘）可以保留 7 天 - 30 天。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expire_days: Option<u64>,
    /// 备份时间范围，格式为：`02:00-06:00`，起点和终点时间目前限制为整点。
    ///
    /// 可以选择的范围为：`00:00-12:00`、`02:00-06:00`、`06:00-10:00`、`10:00-14:00`、`14:00-18:00`、
    /// `18:00-22:00`、`22:00-02:00`。
    ///
    /// 官方说明：该参数将废弃，建议使用 `backup_time_window`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 自动备份方式，仅支持：`physical` - 物理冷备。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_method: Option<String>,
    /// binlog 的保留时间，单位为天。
    ///
    /// 双节点、三节点、云盘版可以保留 7 天 - 3650 天；单节点（云盘）可以保留 7 天 - 30 天。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub binlog_expire_days: Option<u64>,
    /// 备份时间窗。如果设置了该字段，将忽略 `start_time` 字段的设置。
    ///
    /// 比如要设置每周二和周日 10:00-14:00 之间备份，该参数如下：
    /// `{"Monday": "", "Tuesday": "10:00-14:00", "Wednesday": "", "Thursday": "", "Friday": "", "Saturday": "", "Sunday": "10:00-14:00"}`。
    /// 可以设置一周的某几天备份，但是每天的备份时间需要设置为相同的时间段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_time_window: Option<CommonTimeWindow>,
    /// 定期保留开关，`off` - 不开启定期保留策略，`on` - 开启定期保留策略，默认为 `off`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_backup_period_save: Option<String>,
    /// 长期保留开关，该字段功能暂未上线，可忽略。
    ///
    /// `off` - 不开启长期保留策略，`on` - 开启长期保留策略，默认为 `off`。如果开启，则
    /// `backup_period_save_days`、`backup_period_save_interval`、`backup_period_save_count` 参数无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_backup_period_long_term_save: Option<String>,
    /// 定期保留最长天数，最小值：`90`，最大值：`3650`，默认值：`1080`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_period_save_days: Option<u64>,
    /// 定期保留策略周期，可取值：`weekly` - 周，`monthly` - 月，`quarterly` - 季度，`yearly` - 年，
    /// 默认为 `monthly`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_period_save_interval: Option<String>,
    /// 定期保留的备份数量，最小值为 `1`，最大值不超过定期保留策略周期内常规备份个数，默认值为 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_period_save_count: Option<u64>,
    /// 定期保留策略周期起始日期，格式：`YYYY-MM-dd HH:mm:ss`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_backup_period_save_date: Option<String>,
    /// 是否开启数据备份归档策略，`off` - 关闭，`on` - 打开，如果不指定该入参，则保持不变。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_backup_archive: Option<String>,
    /// 数据备份归档起始天数，数据备份达到归档起始天数时进行归档，最小为 180 天，不得大于数据备份保留天数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_archive_days: Option<u64>,
    /// 日志备份归档起始天数，日志备份达到归档起始天数时进行归档，最小为 180 天，不得大于日志备份保留天数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub binlog_archive_days: Option<u64>,
    /// 是否开启日志备份归档策略，`off` - 关闭，`on` - 打开，如果不指定该入参，则保持不变。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_binlog_archive: Option<String>,
    /// 是否开启数据备份标准存储策略，`off` - 关闭，`on` - 打开，如果不指定该入参，则保持不变。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_backup_standby: Option<String>,
    /// 数据备份标准存储起始天数，数据备份达到标准存储起始天数时进行转换。
    ///
    /// 最小为 30 天，不得大于数据备份保留天数。如果开启备份归档，不得大于等于备份归档天数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub backup_standby_days: Option<u64>,
    /// 是否开启日志备份标准存储策略，`off` - 关闭，`on` - 打开，如果不指定该入参，则保持不变。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_binlog_standby: Option<String>,
    /// 日志备份标准存储起始天数，日志备份达到标准存储起始天数时进行转换。
    ///
    /// 最小为 30 天，不得大于日志备份保留天数。如果开启备份归档，不得大于等于备份归档天数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub binlog_standby_days: Option<u64>,
}

/// `ModifyBackupEncryptionStatus` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/86507>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyBackupEncryptionStatusRequest {
    /// 实例 ID，格式如：`cdb-XXXX`。与云数据库控制台页面中显示的实例 ID 相同。
    #[builder(into)]
    pub instance_id: String,
    /// 设置实例新增的自动物理备份文件默认加密状态。可选值为 `on` 或者 `off`。
    #[builder(into)]
    pub encryption_status: String,
    /// 设置实例新增的自动日志备份文件默认加密状态。可选值为 `on` 或者 `off`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub binlog_encryption_status: Option<String>,
}
