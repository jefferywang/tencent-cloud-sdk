//! 快照相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `ApplyInstanceSnapshotRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54391>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ApplyInstanceSnapshotRequest {
    /// 实例 ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/product/1207/47573) 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 快照 ID。可通过 [DescribeSnapshots](https://cloud.tencent.com/document/product/1207/54388) 接口返回值中的 SnapshotId 获取。
    #[builder(into)]
    pub snapshot_id: String,
}

/// `CreateInstanceSnapshotRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54390>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateInstanceSnapshotRequest {
    /// 需要创建快照的实例 ID。可通过 [DescribeInstances](https://cloud.tencent.com/document/product/1207/47573) 接口返回值中的 InstanceId 获取。
    #[builder(into)]
    pub instance_id: String,
    /// 快照名称，最长为 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub snapshot_name: Option<String>,
    /// 标签键和标签值。 如果指定多个标签，则会为指定资源同时创建并绑定该多个标签。 同一个资源上的同一个标签键只能对应一个标签值。如果您尝试添加已有标签键，则对应的标签值会更新为新值。
    /// 如果标签不存在会为您自动创建标签。 数组最多支持10个元素。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateInstanceSnapshotResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54390>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateInstanceSnapshotResponse {
    /// 快照 ID。
    pub snapshot_id: Option<String>,
}

/// `DeleteSnapshotsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54389>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSnapshotsRequest {
    /// 要删除的快照 ID 列表，每次请求批量快照的上限为10个，可通过 DescribeSnapshots 查询。
    #[builder(into)]
    pub snapshot_ids: Vec<String>,
}

/// `DescribeSnapshotsDeniedActionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55535>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSnapshotsDeniedActionsRequest {
    /// 快照 ID 列表,每次请求批量快照的上限是100个。 可通过 DescribeSnapshots 查询。
    #[builder(into)]
    pub snapshot_ids: Vec<String>,
}

/// `DescribeSnapshotsDeniedActionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/55535>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSnapshotsDeniedActionsResponse {
    /// 快照操作限制列表详细信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub snapshot_denied_action_set: Vec<SnapshotDeniedActions>,
}

/// `DescribeSnapshotsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54388>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSnapshotsRequest {
    /// 要查询快照的 ID 列表。每次请求批量快照的上限为 100。 可通过 [DescribeSnapshots](https://cloud.tencent.com/document/product/1207/54388) 接口返回值中的 SnapshotId 获取。 参数不支持同时指定 SnapshotIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub snapshot_ids: Option<Vec<String>>,
    /// 过滤器列表。 snapshot-id 按照【快照 ID】进行过滤。 类型：String 必选：否 可通过 DescribeSnapshots 接口返回值中的 SnapshotId 获取。
    /// disk-id 按照【磁盘 ID】进行过滤。 类型：String 必选：否 可通过 DescribeDisks 接口返回值中的 DiskId 获取。 snapshot-name
    /// 按照【快照名称】进行过滤。 类型：String 必选：否 可通过 DescribeSnapshots 接口返回值中的 SnapshotName 获取。 instance-id 按照【实例 ID
    /// 】进行过滤。 类型：String 必选：否 可通过 DescribeInstances 接口返回值中的 InstanceId 获取。 tag-key 按照【标签键】进行过滤。
    /// 类型：String 必选：否 tag-value 按照【标签值】进行过滤。 类型：String 必选：否 tag:tag-key 按照【标签键值对】进行过滤。
    /// tag-key使用具体的标签键进行替换。 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 5。参数不支持同时指定 SnapshotIds 和 Filters。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 偏移量，默认为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 返回数量，默认为 20，最大值为 100。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeSnapshotsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54388>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSnapshotsResponse {
    /// 快照的数量。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 快照的详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub snapshot_set: Vec<Snapshot>,
}

/// `ModifySnapshotAttributeRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/54387>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySnapshotAttributeRequest {
    /// 快照 ID, 可通过 DescribeSnapshots 查询。
    #[builder(into)]
    pub snapshot_id: String,
    /// 新的快照名称，最长为 60 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub snapshot_name: Option<String>,
}

/// 描述了快照相关信息。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Snapshot {
    /// 快照 ID。
    pub snapshot_id: Option<String>,
    /// 创建此快照的磁盘类型。取值： SYSTEM_DISK：系统盘
    pub disk_usage: Option<String>,
    /// 创建此快照的磁盘 ID。
    pub disk_id: Option<String>,
    /// 创建此快照的磁盘大小，单位 GB。
    pub disk_size: Option<i64>,
    /// 快照名称，用户自定义的快照别名。
    pub snapshot_name: Option<String>,
    /// 快照的状态。取值范围： NORMAL：正常 CREATING：创建中 ROLLBACKING：回滚中。
    pub snapshot_state: Option<String>,
    /// 创建或回滚快照进度百分比，成功后此字段取值为 100。
    pub percent: Option<i64>,
    /// 快照的最新操作，只有创建、回滚快照时记录。 取值如 CreateInstanceSnapshot，RollbackInstanceSnapshot。
    pub latest_operation: Option<String>,
    /// 快照的最新操作状态，只有创建、回滚快照时记录。 取值范围： SUCCESS：表示操作成功 OPERATING：表示操作执行中 FAILED：表示操作失败
    pub latest_operation_state: Option<String>,
    /// 快照最新操作的唯一请求 ID，只有创建、回滚快照时记录。
    pub latest_operation_request_id: Option<String>,
    /// 快照的创建时间。
    pub created_time: Option<String>,
    /// 快照绑定的标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// 快照操作限制列表。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SnapshotDeniedActions {
    /// 快照 ID。
    pub snapshot_id: Option<String>,
    /// 操作限制列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub denied_actions: Vec<DeniedAction>,
}
