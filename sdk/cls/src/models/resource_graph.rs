//! 资源图谱（含数据接入、资源视图）相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{Filter, Tag};

/// `CreateResourceGraph` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137648>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateResourceGraphRequest {
    /// 资源图谱名称。
    #[builder(into)]
    pub name: String,
    /// 资源图谱描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 标签描述列表，可同时绑定标签到相应的主题。
    ///
    /// 最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateResourceGraph` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137648>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateResourceGraphResponse {
    /// 资源图谱 ID。
    pub resource_graph_id: Option<String>,
}

/// `DeleteResourceGraph` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137647>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteResourceGraphRequest {
    /// 待删除的资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
}

/// `ModifyResourceGraph` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137643>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyResourceGraphRequest {
    /// 待修改的资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 修改后的资源图谱名称，需保持租户内唯一。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 修改后的资源图谱描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub description: Option<String>,
    /// 标签描述列表，可同时绑定标签到相应的主题。
    ///
    /// 最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `RetryResourceGraph` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137642>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RetryResourceGraphRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
}

/// `DescribeResourceGraphDetail` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137646>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphDetailRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
}

/// `DescribeResourceGraphDetail` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137646>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphDetailResponse {
    /// 资源图谱详情信息。
    pub resource_graph_detail_info: Option<ResourceGraphDetailInfo>,
}

/// `DescribeResourceGraphs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137644>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphsRequest {
    /// 过滤条件。每次请求的 Filters 上限为 10，Filter.Values 上限为 100。
    ///
    /// - `ResourceGraphId`：按资源图谱 ID 精确匹配
    /// - `Name`：按资源图谱名称模糊匹配
    /// - `Status`：按状态匹配。`0`：初始化中；`1`：就绪；`2`：创建失败；`3`：删除中；`5`：删除失败
    /// - `tagKey`：按照标签键过滤
    /// - `tag:tagKey`：按照标签键值对过滤，`tagKey` 使用具体的标签键替换，例如 `tag:exampleKey`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页数量，取值范围 `[0, 100]`，默认值为 `20`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeResourceGraphs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137644>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphsResponse {
    /// 资源图谱信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resource_graph_infos: Vec<ResourceGraphInfo>,
    /// 总数。
    pub total_count: Option<u64>,
}

/// `DescribeResourceGraphFailureDetail` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137645>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphFailureDetailRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
}

/// `DescribeResourceGraphFailureDetail` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137645>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphFailureDetailResponse {
    /// 失败详情信息。
    pub error_message: Option<String>,
    /// 最近一次失败时间，秒级时间戳。
    pub last_failed_time: Option<i64>,
    /// 重试次数。
    pub retry_count: Option<u64>,
    /// 首次失败时间，秒级时间戳。
    pub first_failed_at: Option<i64>,
    /// 引起失败的操作，如 `create`。
    pub operation: Option<String>,
}

/// `CreateResourceGraphProductIngestTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137662>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateResourceGraphProductIngestTaskRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 接入任务名称。
    #[builder(into)]
    pub name: String,
    /// 待接入的云产品，支持 `tke`、`cdb`、`mongodb`、`redis`。
    #[builder(into)]
    pub cloud_product: String,
    /// 实例选择方案。`0`：所有实例；`1`：按标签选择；`2`：手动选择。
    pub selection_mode: u64,
    /// 实例 ID。手动选择实例时需要填写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// eBPF 采集规则。
    #[serde(rename = "EBPFCollectRule", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ebpf_collect_rule: Option<EBPFCollectRule>,
    /// 标签。按标签选择实例时需要填写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateResourceGraphProductIngestTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137662>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateResourceGraphProductIngestTaskResponse {
    /// 接入任务 ID。
    pub task_id: Option<String>,
    /// 接入任务状态。
    ///
    /// `0`：初始化中；`1`：正常；`2`：接入失败；`3`：删除中；`4`：已删除；`5`：删除失败；
    /// `6`：修改中；`7`：修改失败。
    pub status: Option<u64>,
}

/// `DeleteResourceGraphProductIngestTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137661>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteResourceGraphProductIngestTaskRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 接入任务 ID。
    #[builder(into)]
    pub task_id: String,
}

/// `ModifyResourceGraphProductIngestTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137656>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyResourceGraphProductIngestTaskRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 待修改的任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 实例选择方案。`0`：所有实例；`1`：按标签选择；`2`：手动选择。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub selection_mode: Option<u64>,
    /// 实例 ID。手动选择实例时需要填写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_ids: Option<Vec<String>>,
    /// eBPF 采集规则（仅 eBPF 产品）。
    #[serde(rename = "EBPFCollectRule", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ebpf_collect_rule: Option<EBPFCollectRule>,
    /// 标签。按标签选择实例时需要填写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `RetryResourceGraphProductIngestTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137655>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RetryResourceGraphProductIngestTaskRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 接入任务 ID。
    #[builder(into)]
    pub task_id: String,
}

/// `DescribeResourceGraphProductIngestTaskDetail` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137659>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphProductIngestTaskDetailRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 接入任务 ID。
    #[builder(into)]
    pub task_id: String,
}

/// `DescribeResourceGraphProductIngestTaskDetail` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137659>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphProductIngestTaskDetailResponse {
    /// 接入任务详情。
    pub product_ingest_task_detail: Option<ProductIngestTaskDetail>,
}

/// `DescribeResourceGraphProductIngestTaskList` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137658>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphProductIngestTaskListRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 100。
    ///
    /// - `taskId`：按照接入任务 ID 过滤，默认为模糊匹配
    /// - `product`：按照接入产品过滤，默认为模糊匹配
    /// - `name`：按照接入任务名称过滤，默认为模糊匹配
    /// - `status`：按照接入任务状态过滤。`0`：初始化中；`1`：已接入；`2`：接入失败；`3`：删除中；`5`：删除失败
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页偏移量，默认 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页数量，默认 `20`，最大 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeResourceGraphProductIngestTaskList` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137658>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphProductIngestTaskListResponse {
    /// 接入任务列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub product_ingest_task_items: Vec<ProductIngestTaskItem>,
    /// 筛选后总数。
    pub total_count: Option<u64>,
}

/// `DescribeResourceGraphIngestTaskFailureDetail` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137660>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphIngestTaskFailureDetailRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 接入任务 ID。
    #[builder(into)]
    pub task_id: String,
}

/// `DescribeResourceGraphIngestTaskFailureDetail` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137660>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphIngestTaskFailureDetailResponse {
    /// 接入任务报错信息详情。
    pub error_message: Option<String>,
    /// 最近一次失败时间，秒级时间戳。
    pub last_failed_time: Option<i64>,
    /// 重试次数。
    pub retry_count: Option<u64>,
    /// 第一次失败时间，秒级时间戳。
    pub first_failed_at: Option<i64>,
    /// 引起失败的操作，如 `create`。
    pub operation: Option<String>,
}

/// `DescribeResourceGraphTkeClusterStatus` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137657>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphTkeClusterStatusRequest {
    /// 待检测的 TKE 集群 ID。
    #[builder(into)]
    pub cluster_ids: Vec<String>,
}

/// `DescribeResourceGraphTkeClusterStatus` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137657>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphTkeClusterStatusResponse {
    /// 已接入的 TKE 集群信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub connected_cluster_infos: Vec<ResourceGraphTkeClusterInfo>,
    /// 未接入的 TKE 集群 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub unconnected_cluster_ids: Vec<String>,
}

/// `DescribeResourceGraphEntities` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137653>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphEntitiesRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 过滤条件。每次请求的 Filters 上限为 10。
    ///
    /// - `Product`：按产品分组精确匹配，可用 `all`、`business_service`、`tke`、`cdb`、`redis`、`mongodb`
    /// - `EntityClassName`：按实体类型精确匹配，如 `all`、`tc.tke.cluster`、`k8s.pod`，可选值见官方文档
    /// - `Name`：按实体名称模糊匹配
    /// - `ResourceId`：按实体资源 ID 精确匹配
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页游标，取上一次响应的 `next_cursor`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub next_cursor: Option<String>,
    /// 分页单页数量，默认 `20`，最大 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 查询开始时间，官方标注单位为毫秒，但示例值为秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub from_time: Option<i64>,
    /// 查询结束时间，官方标注单位为毫秒，但示例值为秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub to_time: Option<i64>,
}

/// `DescribeResourceGraphEntities` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137653>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphEntitiesResponse {
    /// 实体列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub entity_infos: Vec<EntityInfo>,
    /// 是否还有下一页。`0`：没有下一页；`1`：还有下一页。
    pub has_more: Option<u64>,
    /// 分页的游标，有值则下次分页请求原样带上，无值则表示无下一页。
    pub next_cursor: Option<String>,
}

/// `DescribeResourceGraphEntityDependency` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137652>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphEntityDependencyRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 实体 ID。
    #[builder(into)]
    pub entity_id: String,
    /// 距离实体的深度。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub depth: Option<u64>,
    /// 返回数量。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 查询范围的开始时间，官方标注单位为毫秒，但示例值为秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub from_time: Option<i64>,
    /// 查询范围的结束时间，官方标注单位为毫秒，但示例值为秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub to_time: Option<i64>,
}

/// `DescribeResourceGraphEntityDependency` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137652>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphEntityDependencyResponse {
    /// 拓扑图（节点 + 边）。
    pub topology: Option<DependencyTopology>,
}

/// `DescribeResourceGraphEntityDetail` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137651>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeResourceGraphEntityDetailRequest {
    /// 实体 ID。
    #[builder(into)]
    pub entity_id: String,
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 查询范围的开始时间，官方标注单位为毫秒，但示例值为秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub from_time: Option<i64>,
    /// 查询范围的结束时间，官方标注单位为毫秒，但示例值为秒级时间戳。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub to_time: Option<i64>,
}

/// `DescribeResourceGraphEntityDetail` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137651>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeResourceGraphEntityDetailResponse {
    /// 实体信息。
    pub entity_info: Option<EntityInfo>,
}

/// `ModifyResourceGraphEntityTopicsRelation` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/137650>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyResourceGraphEntityTopicsRelationRequest {
    /// 资源图谱 ID。
    #[builder(into)]
    pub resource_graph_id: String,
    /// 实体 ID。
    ///
    /// 仅支持手动关联 TKE 以下实体：node、pod、deployment、statefulset、daemonset。
    #[builder(into)]
    pub entity_id: String,
    /// 资源图谱实体关联的主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_infos: Option<Vec<ResourceGraphEntityRelatedTopic>>,
}

/// 资源图谱基本信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourceGraphInfo {
    /// 资源图谱 ID。
    pub resource_graph_id: Option<String>,
    /// 工作区名称。
    pub name: Option<String>,
    /// 工作区描述。
    pub description: Option<String>,
    /// 工作区状态。
    ///
    /// `0`：初始化中；`1`：成功；`2`：失败；`3`：删除中；`4`：已删除；`5`：删除失败。
    pub status: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
    /// 关联的日志集。
    pub relation_logset: Option<RelationLogset>,
    /// 关联的主题。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub relation_topics: Vec<RelationTopic>,
    /// 工作区绑定的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// 资源图谱详情信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourceGraphDetailInfo {
    /// 资源图谱 ID。
    pub resource_graph_id: Option<String>,
    /// 工作区名称。
    pub name: Option<String>,
    /// 工作区描述。
    pub description: Option<String>,
    /// 工作区状态。
    ///
    /// `0`：初始化中；`1`：成功；`2`：失败；`3`：删除中；`4`：已删除；`5`：删除失败。
    pub status: Option<u64>,
    /// 已接入产品数量。
    pub access_count: Option<u64>,
    /// 接入的产品列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub products: Vec<String>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
    /// 关联的日志集。
    pub relation_logset: Option<RelationLogset>,
    /// 关联的主题。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub relation_topics: Vec<RelationTopic>,
    /// 工作区绑定的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
}

/// 工作区关联的日志集
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RelationLogset {
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 日志集名称。
    pub logset_name: Option<String>,
}

/// 工作区关联的主题
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RelationTopic {
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志主题名称。
    pub topic_name: Option<String>,
    /// 日志主题类型。`entity`：实体主题；`relation`：关系主题；`ebpf`：eBPF 采集主题。
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
}

/// eBPF 采集规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EBPFCollectRule {
    /// 采集规则名称。
    #[builder(into)]
    pub rule_name: String,
    /// 采集对象。`1`：所有进程。
    pub track_target: u64,
    /// 三维过滤器。
    pub filters: EBPFCollectFilters,
}

/// eBPF 三维过滤器集合
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EBPFCollectFilters {
    /// 进程名过滤。
    pub process_name: EBPFProcessNameFilter,
    /// 目的端点过滤。
    pub dest_endpoint: EBPFDestEndpointFilter,
    /// DNS 过滤。
    #[serde(rename = "DNS")]
    pub dns: EBPFDNSFilter,
}

/// eBPF 进程名过滤器
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EBPFProcessNameFilter {
    /// 过滤模式。`0`：不过滤；`1`：白名单；`2`：黑名单。
    pub mode: u64,
    /// 进程名列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub process_names: Option<Vec<String>>,
}

/// eBPF 目的 IP/端口过滤器
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EBPFDestEndpointFilter {
    /// 过滤模式。`0`：不过滤；`1`：白名单；`2`：黑名单。
    pub mode: u64,
    /// 端点列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub endpoints: Option<Vec<EBPFEndpoint>>,
}

/// eBPF 目的端点（IP + 可选端口）
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EBPFEndpoint {
    /// 目标 IP，支持 IPv4/IPv6。
    #[serde(rename = "IP")]
    #[builder(into)]
    pub ip: String,
    /// 目标端口（1 ～ 65535），为空表示仅按 IP 过滤。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub port: Option<u64>,
}

/// eBPF DNS 过滤器
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EBPFDNSFilter {
    /// 过滤模式。`0`：不过滤；`1`：白名单；`2`：黑名单。
    pub mode: u64,
    /// 域名列表，支持 `*.example.com` 通配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domains: Option<Vec<String>>,
}

/// 产品接入任务详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProductIngestTaskDetail {
    /// 接入任务 ID。
    pub task_id: Option<String>,
    /// 接入任务信息。
    pub product_ingest_task_item: Option<ProductIngestTaskItem>,
    /// 接入实例选择方式。`0`：全部实例；`1`：按标签筛选；`2`：手动选择。
    pub selection_mode: Option<u64>,
    /// 所选实例 ID 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_ids: Vec<String>,
    /// 所选接入实例所处范围标签。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// eBPF 采集规则。
    #[serde(rename = "EBPFCollectRule")]
    pub ebpf_collect_rule: Option<EBPFCollectRule>,
}

/// 产品接入任务信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProductIngestTaskItem {
    /// 接入任务 ID。
    pub task_id: Option<String>,
    /// 接入任务名称。
    pub name: Option<String>,
    /// 产品分组，如 `tke`。
    pub product: Option<String>,
    /// 状态。
    ///
    /// `0`：接入中；`1`：已接入；`2`：接入失败；`3`：删除中；`4`：已删除；`5`：删除失败。
    pub status: Option<u64>,
    /// 接入任务创建时间，官方标注单位为毫秒，但示例值为秒级时间戳。
    pub create_time: Option<i64>,
    /// 接入任务修改时间，官方标注单位为毫秒，但示例值为秒级时间戳。
    pub update_time: Option<i64>,
}

/// 资源图谱 TKE 集群接入信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourceGraphTkeClusterInfo {
    /// TKE 集群 ID。
    pub cluster_id: Option<String>,
    /// 资源图谱 ID。
    pub resource_graph_id: Option<String>,
    /// 资源图谱名称。
    pub resource_graph_name: Option<String>,
    /// 资源图谱接入任务 ID。
    pub task_id: Option<String>,
    /// 资源图谱接入任务名称。
    pub task_name: Option<String>,
}

/// 实体详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EntityInfo {
    /// 实体 ID。
    pub entity_id: Option<String>,
    /// 实体所属域，如 `tc`、`k8s`。
    pub domain: Option<String>,
    /// 实体所属产品。
    pub product: Option<String>,
    /// 实体名称。
    pub entity_name: Option<String>,
    /// 实体类名称，如 `tc.tke.cluster`。
    pub entity_class_name: Option<String>,
    /// 动态属性。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub attributes: Vec<EntityAttribute>,
    /// 标签列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 关联日志主题。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub related_log_topics: Vec<RelatedTopicItem>,
    /// 实体资源 ID。
    pub resource_id: Option<String>,
}

/// 实体动态属性键值对
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EntityAttribute {
    /// 属性键。
    pub key: Option<String>,
    /// 属性值。
    pub value: Option<String>,
}

/// 实体已关联主题
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RelatedTopicItem {
    /// 主题 ID。
    pub topic_id: Option<String>,
    /// 主题地域。
    pub region: Option<String>,
    /// 日志类型。`Auditlog`：审计日志；`Eventlog`：事件日志；`ComponentLog`：组件日志。
    pub log_type: Option<String>,
    /// 主题类型。`0`：日志主题；`1`：指标主题。
    pub biz_type: Option<u64>,
}

/// 资源图谱实体关联的日志主题信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ResourceGraphEntityRelatedTopic {
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 日志主题所在地域。
    #[builder(into)]
    pub region: String,
    /// 日志类型。`bussinesslog`：业务日志（官方取值拼写如此）。
    #[builder(into)]
    pub log_type: String,
    /// 主题类型。`0`：日志主题；`1`：指标主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub biz_type: Option<u64>,
}

/// 拓扑图（节点 + 边）
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DependencyTopology {
    /// 节点列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub nodes: Vec<TopologyNode>,
    /// 边列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub edges: Vec<TopologyEdge>,
}

/// 拓扑节点
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopologyNode {
    /// 实体 ID。
    pub entity_id: Option<String>,
    /// 实体名称。
    pub name: Option<String>,
    /// 实体所属域。
    pub domain: Option<String>,
    /// 实体所在产品。
    pub product: Option<String>,
    /// 实体类型，如 `k8s.node`。
    pub entity_class_name: Option<String>,
    /// 距离中心节点深度。
    pub depth: Option<i64>,
}

/// 拓扑边
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopologyEdge {
    /// 源实体 ID。
    pub src_entity_id: Option<String>,
    /// 目的实体 ID。
    pub dst_entity_id: Option<String>,
    /// 关系类型。`contains`：包含关系；`same_as`：等价关系；`calls`：调用关系。
    pub relation_type: Option<String>,
}
