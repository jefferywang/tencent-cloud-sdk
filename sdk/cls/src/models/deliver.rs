//! Splunk 投递、RemoteWrite 与跨账号投递相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::common::Filter;

/// `CreateSplunkDeliver` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126749>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateSplunkDeliverRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// Splunk 投递任务名称。不能为空，长度不大于 256，只能包含字母、数字、下划线和 `-`。
    #[builder(into)]
    pub name: String,
    /// 目标配置的网络信息。
    pub net_info: NetInfo,
    /// Splunk 投递任务元信息。
    pub metadata_info: MetadataInfo,
    /// 是否开启服务日志。`1`：关闭；`2`：开启（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_service_log: Option<u64>,
    /// 高级配置：是否启用索引器。`1`：不启用（默认）；`2`：启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index_ack: Option<u64>,
    /// 高级配置：数据来源，不超过 64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source: Option<String>,
    /// 高级配置：数据来源类型，不超过 64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_type: Option<String>,
    /// 高级配置：Splunk 写入的索引，不超过 64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index: Option<String>,
    /// 高级配置：通道。启用索引器时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub channel: Option<String>,
    /// 日志预过滤，对写入 Splunk 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
    /// 高级配置：跨账户投递用户角色授权信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external_role: Option<ExternalRole>,
}

/// `CreateSplunkDeliver` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126749>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateSplunkDeliverResponse {
    /// Splunk 投递任务 ID。
    pub task_id: Option<String>,
}

/// `DeleteSplunkDeliver` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126748>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteSplunkDeliverRequest {
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribeSplunkDelivers` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126747>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSplunkDeliversRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `taskId`：按照任务 ID 过滤
    /// - `name`：按照任务名称过滤
    /// - `statusFlag`：按照状态过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeSplunkDelivers` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126747>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSplunkDeliversResponse {
    /// Splunk 投递任务信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<SplunkDeliverInfo>,
    /// 符合条件的任务总数。
    pub total: Option<u64>,
}

/// `DescribeSplunkPreview` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126746>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSplunkPreviewRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// Splunk 投递任务元信息。
    pub metadata_info: MetadataInfo,
    /// 投递 Splunk 过滤原始日志语句。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
}

/// `DescribeSplunkPreview` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126746>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSplunkPreviewResponse {
    /// 预览结果。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub preview_infos: Vec<String>,
    /// 数据过滤结果。
    pub filter_stats: Option<FilterStatistics>,
}

/// `ModifySplunkDeliver` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126745>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifySplunkDeliverRequest {
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 投递任务名称。不能为空，长度不大于 256，只能包含字母、数字、下划线和 `-`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 投递任务启用状态。`0`：禁用；`1`：启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable: Option<u64>,
    /// 目标配置的网络信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub net_info: Option<NetInfo>,
    /// Splunk 投递任务元信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata_info: Option<MetadataInfo>,
    /// 是否启用服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_service_log: Option<u64>,
    /// 高级配置：是否启用索引器。`1`：不开启（默认）；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index_ack: Option<u64>,
    /// 高级配置：数据来源，不超过 64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source: Option<String>,
    /// 高级配置：数据来源类型，不超过 64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_type: Option<String>,
    /// 高级配置：Splunk 写入的索引，不超过 64 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub index: Option<String>,
    /// 高级配置：通道。启用索引器时不能为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub channel: Option<String>,
    /// 对写入 Splunk 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
    /// 高级配置：跨账户投递用户角色授权信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external_role: Option<ExternalRole>,
}

/// `DescribeRemoteWriteTasks` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134201>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeRemoteWriteTasksRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `taskId`：按照任务 ID 过滤
    /// - `topicId`：按照日志主题过滤
    /// - `taskStatus`：按照任务运行状态过滤。`1`：运行中；`2`：停止；`3`：异常
    /// - `name`：按照任务名称模糊过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeRemoteWriteTasks` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134201>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeRemoteWriteTasksResponse {
    /// RemoteWrite 信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<RemoteWriteInfo>,
    /// RemoteWrite 信息总条数。
    pub total_count: Option<u64>,
}

/// `DeleteRemoteWriteTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134202>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteRemoteWriteTaskRequest {
    /// RemoteWrite 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
}

/// `CreateRemoteWriteTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134203>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateRemoteWriteTaskRequest {
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 任务名称。
    #[builder(into)]
    pub name: String,
    /// 目标服务名称，如 `TencentCloud_Prometheus`。
    #[builder(into)]
    pub target: String,
    /// 目标地址。
    #[serde(rename = "RemoteWriteURL")]
    #[builder(into)]
    pub remote_write_url: String,
    /// 鉴权类型。`0`：无鉴权；`1`：basic_auth；`2`：token。
    pub auth_type: u64,
    /// 网络类型。`1`：内网；`2`：外网。
    pub net_type: u64,
    /// 私有网络 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 鉴权信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auth_info: Option<RemoteWriteAuthInfo>,
    /// 后端服务类型。`0`：CVM；`1025`：CLB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_gateway_type: Option<i64>,
    /// 云时序数据库实例 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
}

/// `CreateRemoteWriteTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134203>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateRemoteWriteTaskResponse {
    /// RemoteWrite 任务 ID。
    pub task_id: Option<String>,
}

/// `ModifyRemoteWriteTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134200>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyRemoteWriteTaskRequest {
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 任务状态。`0`：关闭；`1`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable: Option<u64>,
    /// RemoteWrite 任务名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 网络类型。`1`：内网；`2`：外网。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub net_type: Option<u64>,
    /// 私有网络 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 目标服务名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target: Option<String>,
    /// 目标地址。
    #[serde(rename = "RemoteWriteURL", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remote_write_url: Option<String>,
    /// 鉴权类型。`0`：无鉴权；`1`：basic_auth；`2`：token。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auth_type: Option<u64>,
    /// 鉴权信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auth_info: Option<RemoteWriteAuthInfo>,
    /// 后端服务类型。`-1`：没有；`0`：CVM；`1025`：CLB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_gateway_type: Option<i64>,
    /// 云时序数据库实例 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
}

/// `CreateCLSDeliverTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/138200>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCLSDeliverTaskRequest {
    /// 任务名称，格式：`^[a-zA-Z0-9_-]{1,64}$`。
    #[builder(into)]
    pub task_name: String,
    /// 源主题信息。
    pub source_topic_config: SourceTopicConfig,
    /// 目标主题信息。
    pub target_topic_config: TargetTopicConfig,
    /// 投递规则。
    pub deliver_rule: DeliverRule,
    /// 合规承诺。`1`：同意数据跨域传输条款。
    pub compliance: u64,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 日志附加信息配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub append_field_config: Option<AppendFieldConfigInfo>,
}

/// `CreateCLSDeliverTask` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/138200>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCLSDeliverTaskResponse {
    /// 任务 ID。
    pub task_id: Option<String>,
}

/// `DeleteCLSDeliverTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/138199>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteCLSDeliverTaskRequest {
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
}

/// `ModifyCLSDeliverTask` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/138197>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCLSDeliverTaskRequest {
    /// 任务 ID。
    #[builder(into)]
    pub task_id: String,
    /// 任务名称，格式：`^[a-zA-Z0-9_-]{1,64}$`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub task_name: Option<String>,
    /// 源主题信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_topic_config: Option<SourceTopicConfig>,
    /// 目标主题信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_topic_config: Option<TargetTopicConfig>,
    /// 投递规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub deliver_rule: Option<DeliverRule>,
    /// 状态。`0`：运行；`1`：暂停。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable: Option<u64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 日志附加信息配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub append_field_config: Option<AppendFieldConfigInfo>,
}

/// `DescribeCLSDeliverTasks` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/138198>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCLSDeliverTasksRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `taskId`：按照任务 ID 过滤
    /// - `taskName`：按照任务名称过滤
    /// - `sourceLogsetId`：按照源日志集过滤
    /// - `targetLogsetId`：按照目标日志集过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeCLSDeliverTasks` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/138198>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCLSDeliverTasksResponse {
    /// 投递任务信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<CLSDeliverTaskInfo>,
    /// 符合条件的任务总数。
    pub total: Option<u64>,
}

/// Splunk 投递任务目标配置的网络信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NetInfo {
    /// 网络地址。
    #[builder(into)]
    pub host: String,
    /// 端口。
    pub port: u64,
    /// 认证 token。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub token: SecretString,
    /// 网络类型。`1`：内网；`2`：外网。
    pub net_type: u64,
    /// 所属网络，网络类型为内网时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vpc_id: Option<String>,
    /// 网络服务类型，网络类型为内网时必填。
    ///
    /// `0`：云上 CVM；`3`：云上专线网关；`11`：云联网；`1025`：云上 CLB。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub virtual_gateway_type: Option<u64>,
    /// 认证机制，是否使用 SSL，默认不使用。
    #[serde(rename = "IsSSL", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_ssl: Option<bool>,
}

impl NetInfo {
    /// 暴露认证 token 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn token(&self) -> &str {
        self.token.expose_secret()
    }
}

/// Splunk 任务投递元信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetadataInfo {
    /// 数据格式，`rawlog` 或 `json`。
    #[builder(into)]
    pub format: String,
    /// 投递字段。
    ///
    /// 包括 `__SOURCE__`、`__FILENAME__`、`__TIMESTAMP__`、`__HOSTNAME__`、`__PKG_ID__`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub meta_fields: Option<Vec<String>>,
    /// 是否投递 TAG 字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_tag: Option<bool>,
    /// JSON 是否平铺，投递 TAG 字段时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_json_tiled: Option<bool>,
}

/// 跨账户投递外部角色
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExternalRole {
    /// 用户角色 RoleArn。
    #[builder(into)]
    pub role_arn: String,
    /// 用户角色名称。
    #[builder(into)]
    pub external_id: String,
}

/// 投递类任务数据过滤统计信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FilterStatistics {
    /// 原始日志数。
    pub original_count: Option<u64>,
    /// 过滤后日志数。
    pub filtered_count: Option<u64>,
    /// 过滤后结果。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub filtered_result: Vec<String>,
}

/// Splunk 投递任务信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SplunkDeliverInfo {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 任务名称。
    pub name: Option<String>,
    /// 用户 ID。
    pub uin: Option<u64>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 任务状态。`1`：运行中；`2`：暂停；`3`：异常。
    pub status: Option<u64>,
    /// 启用状态。`0`：禁用；`1`：启用。
    pub enable: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
    /// 目标配置的网络信息。
    pub net_info: Option<NetInfo>,
    /// Splunk 投递任务元信息。
    pub metadata: Option<MetadataInfo>,
    /// 是否启用服务日志。`1`：关闭；`2`：开启。
    pub has_service_log: Option<u64>,
    /// 高级配置：数据来源。
    pub source: Option<String>,
    /// 高级配置：数据来源类型。
    pub source_type: Option<String>,
    /// 高级配置：Splunk 写入的索引。
    pub index: Option<String>,
    /// 高级配置：是否启用索引器。`1`：不开启；`2`：开启。
    pub index_ack: Option<u64>,
    /// 高级配置：通道。
    pub channel: Option<String>,
    /// 对写入 Splunk 的原始数据进行预过滤处理的语句。
    #[serde(rename = "DSLFilter")]
    pub dsl_filter: Option<String>,
    /// 高级配置：跨账户投递参数。
    pub external_role: Option<ExternalRole>,
}

/// RemoteWrite 鉴权信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RemoteWriteAuthInfo {
    /// basic auth 用户名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub username: Option<String>,
    /// basic auth 密码。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub password: Option<SecretString>,
    /// 鉴权 token。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub token: Option<SecretString>,
}

impl RemoteWriteAuthInfo {
    /// 暴露 basic auth 密码明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn password(&self) -> Option<&str> {
        self.password.as_ref().map(|v| v.expose_secret())
    }

    /// 暴露鉴权 token 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn token(&self) -> Option<&str> {
        self.token.as_ref().map(|v| v.expose_secret())
    }
}

/// RemoteWrite 配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RemoteWriteInfo {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// RemoteWrite 任务名称。
    pub name: Option<String>,
    /// 网络类型。`1`：内网；`2`：外网。
    pub net_type: Option<u64>,
    /// 私有网络 ID。
    pub vpc_id: Option<String>,
    /// 任务运行状态。`1`：运行中；`2`：暂停；`3`：失败。
    pub status: Option<u64>,
    /// 创建时间。格式：`YYYY-MM-DD HH:mm:ss`。
    pub create_time: Option<String>,
    /// 更新时间。格式：`YYYY-MM-DD HH:mm:ss`。
    pub update_time: Option<String>,
    /// 目标服务名称。
    pub target: Option<String>,
    /// 目标地址。
    #[serde(rename = "RemoteWriteURL")]
    pub remote_write_url: Option<String>,
    /// 鉴权类型。`0`：无鉴权；`1`：basic_auth；`2`：token。
    pub auth_type: Option<u64>,
    /// 鉴权信息。
    pub auth_info: Option<RemoteWriteAuthInfo>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 任务状态。
    pub enable: Option<u64>,
    /// 后端服务类型。`-1`：没有；`0`：CVM；`1025`：CLB。
    pub virtual_gateway_type: Option<i64>,
    /// 云时序数据库实例 ID。
    pub instance_id: Option<String>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
}

/// 源日志主题配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SourceTopicConfig {
    /// 日志主题筛选方式。`1`：静态选择。
    pub topic_filter_type: u64,
    /// 源日志集 ID。
    #[builder(into)]
    pub logset_id: String,
    /// 源日志主题列表，`topic_filter_type` 为 `1` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topics: Option<Vec<SourceTopicInfo>>,
}

/// 源日志主题信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SourceTopicInfo {
    /// 日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
}

/// 目标主题配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TargetTopicConfig {
    /// 目标账号类型。`1`：当前主账号；`2`：其他主账号。
    pub account_type: u64,
    /// 目标地域，如 `ap-guangzhou`。
    #[builder(into)]
    pub region: String,
    /// 目标日志集 ID。
    #[builder(into)]
    pub logset_id: String,
    /// 目标日志主题 ID。
    #[builder(into)]
    pub topic_id: String,
    /// 角色 ARN，`account_type` 为 `2` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
    /// 外部 ID，`account_type` 为 `2` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external_id: Option<String>,
}

/// 投递规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeliverRule {
    /// 数据投递范围。`1`：历史 + 新增数据；`2`：自定义时间范围；`3`：仅新增。
    pub data_scope: u64,
    /// 开始时间，秒级时间戳。`data_scope` 为 `1`、`2` 时必填，为 `3` 时不填写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<i64>,
    /// 结束时间，秒级时间戳，不填则持续投递。`data_scope` 为 `2` 时必填，为 `1`、`3` 时不填写。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<i64>,
}

/// 日志附加信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AppendFieldConfigInfo {
    /// 系统来源字段，系统自动获取对应值。可选值：`uin`、`region`、`topic_id`、`logset_id`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_fields: Option<Vec<String>>,
    /// 自定义字段键值对，最多 5 个。
    ///
    /// 字段名非空、同一任务内不重复，且不得与已选来源字段的 Key 重复。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_fields: Option<Vec<CustomField>>,
}

/// 自定义字段键值对
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomField {
    /// 自定义字段键。不能以 `source_` 开头，不能为空字符串，长度最多为 64。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key: Option<String>,
    /// 自定义字段值。不能为空字符串，长度最多为 128。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub value: Option<String>,
}

/// 跨账号投递任务信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CLSDeliverTaskInfo {
    /// 任务 ID。
    pub task_id: Option<String>,
    /// 任务名称。
    pub task_name: Option<String>,
    /// 主账号 ID。
    pub uin: Option<u64>,
    /// 源主题信息。
    pub source_topic_config: Option<SourceTopicConfig>,
    /// 目标主题信息。
    pub target_topic_config: Option<TargetTopicConfig>,
    /// 投递规则。
    pub deliver_rule: Option<DeliverRule>,
    /// 合规承诺。
    pub compliance: Option<u64>,
    /// 任务状态。`0`：运行中；`1`：已暂停；`2`：已完成；`3`：异常。
    pub status: Option<u64>,
    /// 状态。`0`：运行；`1`：暂停。
    pub enable: Option<u64>,
    /// 任务进度百分比。
    pub progress: Option<u64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
    /// 日志附加信息配置。
    pub append_field_config: Option<AppendFieldConfigInfo>,
}
