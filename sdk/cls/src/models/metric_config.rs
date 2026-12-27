//! 指标采集配置相关接口的请求与响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::Filter;
use super::metric_types::{
    BaseMetricCollectConfig, HostMetricConfig, HostMetricItem, MetricCollectConfig,
    MetricConfigLabel, MetricSpec, MetricYamlSpec, Relabeling,
};

/// `CreateHostMetricConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126735>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateHostMetricConfigRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 名称，长度不超过 64 字符。
    #[builder(into)]
    pub name: String,
    /// 机器组 ID 列表。最多支持 100 个机器组。
    #[builder(into)]
    pub machine_group_ids: Vec<String>,
    /// 采集频率，单位：ms。最小支持 5000ms。
    pub interval: u64,
    /// 采集项，支持 `cpu`、`mem`、`net`、`disk`、`system`。目前要求所有采集项都需配置。
    #[builder(into)]
    pub host_metric_items: Vec<HostMetricItem>,
}

/// `CreateHostMetricConfig` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126735>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateHostMetricConfigResponse {
    /// 主机指标采集配置 ID。
    pub config_id: Option<String>,
}

/// `DeleteHostMetricConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126733>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteHostMetricConfigRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 采集配置 ID。
    #[builder(into)]
    pub config_id: String,
}

/// `ModifyHostMetricConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126726>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyHostMetricConfigRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 采集配置 ID。
    #[builder(into)]
    pub config_id: String,
    /// 名称，长度不超过 64 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 机器组 ID 列表。最多支持 100 个机器组。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub machine_group_ids: Option<Vec<String>>,
    /// 采集频率，单位：ms。最小支持 5000ms。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub interval: Option<u64>,
    /// 采集项，支持 `cpu`、`mem`、`net`、`disk`、`system`。目前要求所有采集项都需配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub host_metric_items: Option<Vec<HostMetricItem>>,
}

/// `DescribeHostMetricConfigs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126729>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostMetricConfigsRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `configId`：按照配置 ID 过滤
    /// - `name`：按照配置名称过滤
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

/// `DescribeHostMetricConfigs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126729>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostMetricConfigsResponse {
    /// 总数目。
    pub total_count: Option<u64>,
    /// 主机指标采集配置信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<HostMetricConfig>,
}

/// `CreateMetricConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126734>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateMetricConfigRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 采集配置来源。`0`：自建 K8s；`1`：TKE。
    pub source: u64,
    /// 机器组 ID。
    #[builder(into)]
    pub group_ids: Vec<String>,
    /// 监控类型，不支持修改。`0`：基础监控；`1`：自定义监控。
    #[serde(rename = "Type")]
    pub r#type: u64,
    /// 采集配置方式，不支持修改。
    ///
    /// - `0`：普通配置方式，`type` 只能为 `1`
    /// - `1`：YAML 导入方式，`type` 可以是 `0` 或者 `1`
    pub flag: u64,
    /// 名称，长度不超过 253 字符。
    ///
    /// 校验格式：`[a-z0-9]([-a-z0-9]*[a-z0-9])?(\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
    /// 采集对象，`flag` 为 `0` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub spec: Option<MetricSpec>,
    /// 标签处理，`flag` 为 `0` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_relabels: Option<Vec<Relabeling>>,
    /// 自定义元数据，`flag` 为 `0` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_label: Option<MetricConfigLabel>,
    /// 通信协议 `http`、`https`，`flag` 为 `0` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scheme: Option<String>,
    /// 采集频率，默认 `60s`，`flag` 为 `0` 时生效。由数字和单位（`y`、`w`、`d`、`h`、`m`、`s`、`ms`）组成。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scrape_interval: Option<String>,
    /// 采集超时时间，默认 `30s`，`flag` 为 `0` 时生效。格式与 `scrape_interval` 相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scrape_timeout: Option<String>,
    /// Prometheus 如何处理标签之间的冲突，`flag` 为 `0` 时生效。
    ///
    /// - `false`：配置数据中冲突的标签重命名
    /// - `true`：忽略冲突的服务器端标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub honor_labels: Option<bool>,
    /// 采集配置 YAML 格式字符串，`flag` 为 `1` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub yaml_spec: Option<MetricYamlSpec>,
}

/// `CreateMetricConfig` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126734>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateMetricConfigResponse {
    /// 指标采集配置 ID 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub config_ids: Vec<String>,
}

/// `DeleteMetricConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126732>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteMetricConfigRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 指标采集配置 ID。
    #[builder(into)]
    pub config_id: String,
}

/// `ModifyMetricConfig` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126725>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyMetricConfigRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 指标采集配置 ID。
    #[builder(into)]
    pub config_id: String,
    /// 采集配置来源。`0`：自建 K8s；`1`：TKE。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source: Option<u64>,
    /// 机器组 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub group_ids: Option<Vec<String>>,
    /// 操作状态。`0`：应用；`1`：暂停。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub operate: Option<u64>,
    /// 采集对象，采集配置方式（`flag`）为 `0` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub spec: Option<MetricSpec>,
    /// 标签处理，采集配置方式（`flag`）为 `0` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_relabels: Option<Vec<Relabeling>>,
    /// 自定义元数据，采集配置方式（`flag`）为 `0` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_label: Option<MetricConfigLabel>,
    /// 通信协议 `http`、`https`，采集配置方式（`flag`）为 `0` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scheme: Option<String>,
    /// 采集频率，默认 `60s`，采集配置方式（`flag`）为 `0` 时生效。
    ///
    /// 由数字和单位（`y`、`w`、`d`、`h`、`m`、`s`、`ms`）组成。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scrape_interval: Option<String>,
    /// 采集超时时间，采集配置方式（`flag`）为 `0` 时生效。格式与 `scrape_interval` 相同。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scrape_timeout: Option<String>,
    /// Prometheus 如何处理标签之间的冲突，采集配置方式（`flag`）为 `0` 且监控类型为 `1` 时生效。
    ///
    /// - `false`：配置数据中冲突的标签重命名
    /// - `true`：忽略冲突的服务器端标签
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub honor_labels: Option<bool>,
    /// 采集配置 YAML 格式字符串，采集配置方式（`flag`）为 `1` 时必填。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub yaml_spec: Option<MetricYamlSpec>,
}

/// `DescribeClusterBaseMetricConfigs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126731>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterBaseMetricConfigsRequest {
    /// 机器组 ID。
    #[builder(into)]
    pub group_id: String,
    /// 过滤条件。`topicId`：按照指标主题 ID 过滤。
    ///
    /// 每次请求的 Filters 的上限为 10，所有 Filter.Values 总和上限为 100。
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

/// `DescribeClusterBaseMetricConfigs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126731>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterBaseMetricConfigsResponse {
    /// 总数目。
    pub total_count: Option<u64>,
    /// 指标采集配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub datas: Vec<BaseMetricCollectConfig>,
}

/// `DescribeClusterMetricConfigs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126730>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeClusterMetricConfigsRequest {
    /// 机器组 ID。
    #[builder(into)]
    pub group_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，所有 Filter.Values 总和上限为 100。
    ///
    /// - `configId`：按照指标采集配置 ID 过滤
    /// - `name`：按照配置名称过滤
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

/// `DescribeClusterMetricConfigs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126730>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeClusterMetricConfigsResponse {
    /// 总数目。
    pub total_count: Option<u64>,
    /// 指标采集配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub datas: Vec<MetricCollectConfig>,
}

/// `DescribeTopicBaseMetricConfigs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126728>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTopicBaseMetricConfigsRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。`groupId`：按照机器组 ID 过滤。
    ///
    /// 每次请求的 Filters 的上限为 10，所有 Filter.Values 总和上限为 100。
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

/// `DescribeTopicBaseMetricConfigs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126728>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTopicBaseMetricConfigsResponse {
    /// 总数目。
    pub total_count: Option<u64>,
    /// 指标采集配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub datas: Vec<BaseMetricCollectConfig>,
}

/// `DescribeTopicMetricConfigs` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126727>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTopicMetricConfigsRequest {
    /// 指标日志主题 ID。通过 `DescribeTopics`（`biz_type` 为 `1`）获取。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。每次请求的 Filters 的上限为 10，所有 Filter.Values 总和上限为 100。
    ///
    /// - `configId`：按照指标采集配置 ID 过滤
    /// - `name`：按照配置名称过滤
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

/// `DescribeTopicMetricConfigs` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126727>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTopicMetricConfigsResponse {
    /// 总数目。
    pub total_count: Option<u64>,
    /// 指标采集配置列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub datas: Vec<MetricCollectConfig>,
}
