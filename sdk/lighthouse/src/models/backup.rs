//! 备份点相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `ApplyDiskBackupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84382>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ApplyDiskBackupRequest {
    /// 云硬盘ID，可通过[DescribeDisks](https://cloud.tencent.com/document/api/1207/66093)接口查询。
    #[builder(into)]
    pub disk_id: String,
    /// 云硬盘备份点ID，可通过[DescribeDiskBackups](https://cloud.tencent.com/document/api/1207/84379)接口查询。
    #[builder(into)]
    pub disk_backup_id: String,
}

/// `CreateDiskBackupRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84381>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDiskBackupRequest {
    /// 云硬盘ID，可通过 [DescribeDisks](https://cloud.tencent.com/document/api/1207/66093) 接口返回值中的 DiskId 获取。
    #[builder(into)]
    pub disk_id: String,
    /// 云硬盘备份点名称，最大长度为 90 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_backup_name: Option<String>,
    /// 标签键和标签值。 如果指定多个标签，则会为指定资源同时创建并绑定该多个标签。 同一个资源上的同一个标签键只能对应一个标签值。如果您尝试添加已有标签键，则对应的标签值会更新为新值。
    /// 如果标签不存在会为您自动创建标签。 数组最多支持10个元素。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateDiskBackupResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84381>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDiskBackupResponse {
    /// 备份点ID。
    pub disk_backup_id: Option<String>,
}

/// `DeleteDiskBackupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84380>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteDiskBackupsRequest {
    /// 云硬盘备份点ID列表，可通过 [DescribeDiskBackups](https://cloud.tencent.com/document/api/1207/84379)接口查询。列表长度最大值为100。
    #[builder(into)]
    pub disk_backup_ids: Vec<String>,
}

/// `DescribeDiskBackupsDeniedActionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84378>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDiskBackupsDeniedActionsRequest {
    /// 云硬盘备份点 ID 列表, 可通过 DescribeDiskBackups 接口查询。列表长度最大值为100。
    #[builder(into)]
    pub disk_backup_ids: Vec<String>,
}

/// `DescribeDiskBackupsDeniedActionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84378>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDiskBackupsDeniedActionsResponse {
    /// 云硬盘备份点操作限制列表详细信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_backup_denied_action_set: Vec<DiskBackupDeniedActions>,
}

/// `DescribeDiskBackupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84379>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDiskBackupsRequest {
    /// 查询的云硬盘备份点ID列表。可通过[DescribeDiskBackups](https://cloud.tencent.com/document/product/1207/84379)接口返回值字段DiskBackupSet获取。列表长度最大值为100。参数不支持同时指定 DiskBackupIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_backup_ids: Option<Vec<String>>,
    /// 过滤器列表。 disk-backup-id 按照【云硬盘备份点 ID】进行过滤。 类型：String 必选：否 disk-id 按照【云硬盘 ID】进行过滤。 类型：String 必选：否
    /// disk-backup-state 按照【云硬盘备份点状态】进行过滤。 类型：String 必选：否 取值：参考数据结构 [DiskBackup](https://cloud.tencent.com/document/product/1207/47576#DiskBackup) 下的DiskBackupState取值。 disk-usage
    /// 按照【云硬盘类型】进行过滤。 类型：String 必选：否 取值： – SYSTEM_DISK – 系统盘 – DATA_DISK – 数据盘 tag-key 按照【标签键】进行过滤。
    /// 类型：String 必选：否 tag-value 按照【标签值】进行过滤。 类型：String 必选：否 tag:tag-key 按照【标签键值对】进行过滤。
    /// tag-key使用具体的标签键进行替换。 每次请求的 Filters 的上限为 10，Filter.Values 的上限为5。参数不支持同时指定DiskBackupIds 和 Filters。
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

/// `DescribeDiskBackupsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84379>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDiskBackupsResponse {
    /// 云硬盘备份点的数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 云硬盘备份点信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub disk_backup_set: Vec<DiskBackup>,
}

/// 描述了云硬盘备份点相关信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiskBackup {
    /// 云硬盘备份点ID。
    pub disk_backup_id: Option<String>,
    /// 创建此云硬盘备份点的云硬盘类型。取值： DATA_DISK：数据盘
    pub disk_usage: Option<String>,
    /// 创建此云硬盘备份点的云硬盘 ID。
    pub disk_id: Option<String>,
    /// 创建此云硬盘备份点的云硬盘大小，单位 GB。
    pub disk_size: Option<i64>,
    /// 云硬盘备份点名称，用户自定义的云硬盘备份点别名。
    pub disk_backup_name: Option<String>,
    /// 云硬盘备份点的状态。取值范围： NORMAL：正常。 CREATING：创建中。 ROLLBACKING：回滚中。 DELETING：删除中。
    pub disk_backup_state: Option<String>,
    /// 创建或回滚云硬盘备份点进度百分比，成功后此字段取值为 100。
    pub percent: Option<i64>,
    /// 上一次操作
    pub latest_operation: Option<String>,
    /// 上一次操作状态
    pub latest_operation_state: Option<String>,
    /// 上一次请求ID
    pub latest_operation_request_id: Option<String>,
    /// 创建时间。按照 ISO8601 标准表示，并且使用 UTC 时间。 格式为： YYYY-MM-DDThh:mm:ssZ。
    pub created_time: Option<String>,
    /// 云硬盘备份点绑定的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// 云硬盘备份点操作限制列表。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DiskBackupDeniedActions {
    /// 云硬盘备份点ID。
    pub disk_backup_id: Option<String>,
    /// 操作限制列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub denied_actions: Vec<DeniedAction>,
}

/// `ModifyDiskBackupsAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/84377>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDiskBackupsAttributeRequest {
    /// 云硬盘备份点ID，可通过 [DescribeDiskBackups](https://cloud.tencent.com/document/api/1207/84379) 接口返回值中的 DiskBackupId 获取。列表长度最大值为100。
    #[builder(into)]
    pub disk_backup_ids: Vec<String>,
    /// 云硬盘备份点名称，最大长度 90 。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub disk_backup_name: Option<String>,
}
