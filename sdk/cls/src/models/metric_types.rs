//! 指标采集、指标订阅与预聚合的数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 主机指标采集项
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostMetricItem {
    /// 主机指标采集项类型。`cpu`：CPU；`mem`：内存；`net`：网络；`disk`：磁盘；`system`：系统。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
}

/// 主机指标采集配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct HostMetricConfig {
    /// 采集配置 ID。
    pub config_id: Option<String>,
    /// 采集配置名称。
    pub name: Option<String>,
    /// 采集频率，单位 ms。
    pub interval: Option<u64>,
    /// 采集项。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub host_metric_items: Vec<HostMetricItem>,
    /// 机器组 ID 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub machine_group_ids: Vec<String>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 修改时间，秒级时间戳。
    pub update_time: Option<i64>,
}

/// 指标采集对象
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetricSpec {
    /// 自定义指标采集配置项。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_specs: Option<Vec<CustomMetricSpec>>,
}

/// 自定义指标采集对象
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomMetricSpec {
    /// 端口。取值范围 `[1, 65535]`。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub port: String,
    /// Metric 地址，如 `/metric`。校验格式：`^/[a-zA-Z0-9-_./]*$`。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub path: String,
    /// 命名空间列表，最大支持 100 个，不能重复。
    ///
    /// 单个命名空间的校验格式为 `[a-z0-9]([-a-z0-9]*[a-z0-9])?`，长度不能超过 63。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub namespaces: Option<Vec<String>>,
    /// Pod 标签，最大支持 100 个。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub pod_label: Option<Vec<Label>>,
}

/// 标签
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Label {
    /// 标签的键，不能重复。
    ///
    /// 有效标签键有两个部分：可选前缀和名称，以斜杠（`/`）分隔。名称不超过 63 个字符，前缀为 DNS 子域，总长度不超过 253 个字符。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub key: String,
    /// 标签键值之间的比较关系，例如 `in`、`notin`。不同业务场景支持的比较符不同，参考接口业务描述。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub operate: String,
    /// 标签的值，最大支持 63 个字符。格式：`([A-Za-z0-9][-A-Za-z0-9_.]*)?[A-Za-z0-9]`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub values: Option<Vec<String>>,
}

/// 标签重新标记配置
///
/// 允许动态重写目标、警报、抓取样本和远程写入样本的标签集。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Relabeling {
    /// 基于正则表达式匹配执行的动作，及各动作的必填字段：
    ///
    /// - `replace`：Label 替换，必填 `source_labels`、`separator`、`regex`、`target_label`、`replacement`
    /// - `labeldrop`：丢弃 Label，必填 `regex`
    /// - `labelkeep`：保留 Label，必填 `regex`
    /// - `lowercase`：小写化，必填 `source_labels`、`separator`、`target_label`
    /// - `uppercase`：大写化，必填 `source_labels`、`separator`、`target_label`
    /// - `dropequal`：丢弃指标-完全匹配，必填 `source_labels`、`separator`、`target_label`
    /// - `keepequal`：保留指标-完全匹配，必填 `source_labels`、`separator`、`target_label`
    /// - `drop`：丢弃指标-正则匹配，必填 `source_labels`、`separator`、`regex`
    /// - `keep`：保留指标-正则匹配，必填 `source_labels`、`separator`、`regex`
    /// - `hashmod`：哈希取模，必填 `source_labels`、`separator`、`target_label`、`modulus`
    /// - `labelmap`：Label 映射，必填 `regex`、`replacement`
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub action: String,
    /// 原始 label。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub source_labels: Option<Vec<String>>,
    /// 原始 label 连接符。必填时不能为空串，长度不能超过 256。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub separator: Option<String>,
    /// 目标 label。必填时不能为空串，校验格式：`^[a-zA-Z_][a-zA-Z0-9_]*$`，长度不能超过 256。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub target_label: Option<String>,
    /// 替换值。如果正则表达式匹配，则对其执行替换操作。必填时不能为空串，长度不能超过 256。
    ///
    /// `action` 为 `labelmap` 时有额外的格式校验，见官方文档。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub replacement: Option<String>,
    /// 正则表达式，提取与之匹配的值。必填时不能为空串，必须是一个合法的 RE2。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub regex: Option<String>,
    /// 获取源标签值的哈希值。必填时不能为空，不能为 0。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub modulus: Option<u64>,
}

/// 指标采集 label 配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetricConfigLabel {
    /// 元数据。
    ///
    /// 支持 `namespace`、`pod_name`、`pod_ip`、`pod_uid`、`container_name`、`container_id`、
    /// `image_name`、`cluster_id`、`node_id`、`node_ip`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metadata: Option<Vec<String>>,
    /// 元数据 Pod Label 信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub label: Option<AppointLabel>,
    /// 自定义 label 信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_labels: Option<Vec<CustomLabel>>,
}

/// 元数据 Pod label 标签
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AppointLabel {
    /// 指定标签类型。`0`：所有 Pod label，`keys` 字段无效；`1`：指定 Pod label，`keys` 字段不能为空。
    #[serde(
        rename = "Type",
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub r#type: u64,
    /// 元数据 Pod 标签的键，不能重复。
    ///
    /// 有效标签键有两个部分：可选前缀和名称，以斜杠（`/`）分隔。名称不超过 63 个字符，前缀为 DNS 子域，总长度不超过 253 个字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub keys: Option<Vec<String>>,
}

/// 自定义标签
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomLabel {
    /// 标签的键，最大支持 256 个字符，不能重复。
    ///
    /// 必须以字母或下划线开头，但不可以双下划线（`__`）开头，后面可以跟任意字母、数字或下划线。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub key: String,
    /// 标签的值，最大支持 256 个字符。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub value: String,
}

/// 指标采集 YAML 格式配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetricYamlSpec {
    /// YAML 监控类型。
    ///
    /// - `PodMonitor`、`ServiceMonitor`、`ScrapeConfig`：属于 prometheus-operator
    /// - `ScrapeConfig-prometheus`：属于 prometheus
    #[serde(
        rename = "Type",
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    #[builder(into)]
    pub r#type: String,
    /// YAML 格式的配置内容，示例见官方文档。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub spec: String,
}

/// 基础监控指标采集配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BaseMetricCollectConfig {
    /// 机器组 ID。
    pub group_id: Option<String>,
    /// 基础监控采集配置信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub configs: Vec<MetricCollectConfig>,
}

/// 指标采集配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetricCollectConfig {
    /// 采集配置 ID。
    pub config_id: Option<String>,
    /// 日志主题 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub topic_ids: Vec<String>,
    /// 采集配置来源。`0`：自建 K8s；`1`：TKE。
    pub source: Option<u64>,
    /// 机器组 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub group_ids: Vec<String>,
    /// 监控类型。`0`：基础监控；`1`：自定义监控。
    #[serde(rename = "Type")]
    pub r#type: Option<u64>,
    /// 采集配置方式。`0`：普通配置方式，`type` 只能为 `1`；`1`：YAML 导入方式，`type` 可以是 `0` 或 `1`。
    pub flag: Option<u64>,
    /// 名称，长度不超过 253 字符。
    pub name: Option<String>,
    /// 采集对象，`flag` 为 `0` 时生效。
    pub spec: Option<MetricSpec>,
    /// 标签处理，`flag` 为 `0` 时生效。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub metric_relabels: Vec<Relabeling>,
    /// 自定义元数据，`flag` 为 `0` 时生效。
    pub metric_label: Option<MetricConfigLabel>,
    /// 通信协议 `http`、`https`，`flag` 为 `0` 时生效。
    pub scheme: Option<String>,
    /// 采集频率，如 `60s`，`flag` 为 `0` 时生效。
    pub scrape_interval: Option<String>,
    /// 采集超时时间，如 `30s`，`flag` 为 `0` 且 `type` 为 `1` 时生效。
    pub scrape_timeout: Option<String>,
    /// Prometheus 如何处理标签之间的冲突，`flag` 为 `0` 时生效。
    ///
    /// - `false`：配置数据中冲突的标签重命名
    /// - `true`：忽略冲突的服务器端标签
    pub honor_labels: Option<bool>,
    /// 采集配置 YAML 格式字符串，`flag` 为 `1` 时必填。
    pub yaml_spec: Option<MetricYamlSpec>,
    /// 操作状态。`0`：应用；`1`：暂停。
    pub operate: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
}

/// 指标标签
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetricLabel {
    /// 指标名称。
    #[builder(into)]
    pub key: String,
    /// 指标内容。
    #[builder(into)]
    pub value: String,
}

/// 云产品指标配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetricConfig {
    /// 指标名称。
    #[builder(into)]
    pub metric_name: String,
    /// 统计周期，单位：秒。
    #[builder(into)]
    pub periods: Vec<u64>,
    /// 自定义指标标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub metric_labels: Option<Vec<MetricLabel>>,
}

/// 实例配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceConfig {
    /// 实例维度，如 `["bucket", "appid"]`。
    #[builder(into)]
    pub instance_dimension: Vec<String>,
    /// 实例值。
    #[builder(into)]
    pub instances: Vec<Instance>,
}

/// 实例信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Instance {
    /// 实例信息，与实例维度一一对应。
    #[builder(into)]
    pub values: Vec<String>,
}

/// 云产品指标订阅预览结果实例信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct InstanceData {
    /// 云监控指标名称。
    pub metric_name: Option<String>,
    /// CLS 指标名称。
    #[serde(rename = "CLSMetricName")]
    pub cls_metric_name: Option<String>,
    /// 云产品命名空间。
    pub namespace: Option<String>,
    /// 实例信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dimensions: Vec<Dimension>,
    /// 周期，单位：秒。
    pub period: Option<u64>,
    /// 指标统计值。
    pub value: Option<f64>,
    /// 错误信息。
    pub err_msg: Option<String>,
}

/// 云产品实例维度信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Dimension {
    /// 实例维度名称。
    pub name: Option<String>,
    /// 实例维度值。
    pub value: Option<String>,
}

/// 指标订阅配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MetricSubscribeInfo {
    /// 订阅任务 ID。
    pub task_id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 订阅任务名称。
    pub name: Option<String>,
    /// 云产品命名空间。
    pub namespace: Option<String>,
    /// 指标配置信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub metrics: Vec<MetricConfig>,
    /// 实例配置信息。
    pub instance_info: Option<InstanceConfig>,
    /// 订阅任务开关。`1`：暂停；`2`：启用。
    pub enable: Option<u64>,
    /// 订阅任务运行状态。`0`：创建中；`1`：暂停；`2`：运行中；`3`：异常。
    pub status: Option<u64>,
    /// 订阅任务运行异常时的错误信息。
    pub err_msg: Option<String>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
}

/// 预聚合任务详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RecordingRuleTaskInfo {
    /// 预聚合任务 ID。
    pub task_id: Option<String>,
    /// 源日志主题 ID。
    pub topic_id: Option<String>,
    /// 预聚合任务名称。
    pub name: Option<String>,
    /// 任务创建时间，如 `2023-07-28 11:36:00`。
    pub create_time: Option<String>,
    /// 任务更新时间，如 `2023-07-28 11:36:00`。
    pub update_time: Option<String>,
    /// 任务状态。
    ///
    /// `1`：运行；`2`：停止；`3`：异常-找不到源日志主题；`4`：异常-找不到目标主题；
    /// `5`：访问权限问题；`6`：内部故障；`7`：其他故障。
    pub status: Option<u64>,
    /// 任务启用状态。`1`：开启；`2`：关闭。
    pub enable_flag: Option<u64>,
    /// 调度开始时间，毫秒级时间戳。
    pub process_start_time: Option<i64>,
    /// 调度周期，单位：分钟。
    pub process_period: Option<u64>,
    /// 执行延迟，单位：秒。
    pub process_delay: Option<u64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
    /// 预聚合检索语句。
    pub recording_rule_content: Option<String>,
    /// 指标名称。
    pub metric_name: Option<String>,
    /// 自定义指标名称。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub custom_metric_labels: Vec<MetricLabel>,
    /// YAML 配置文件 ID。
    pub yaml_id: Option<String>,
    /// YAML 配置文件名称。
    pub yaml_config_name: Option<String>,
    /// 目标日志主题 ID。
    pub dst_topic_id: Option<String>,
}

/// 预聚合 YAML 任务详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RecordingRuleYamlTaskInfo {
    /// YAML 配置文件 ID。
    pub yaml_id: Option<String>,
    /// 源日志主题 ID。
    pub topic_id: Option<String>,
    /// 目标日志主题 ID。
    pub dst_topic_id: Option<String>,
    /// 任务创建时间，如 `2023-07-28 11:36:00`。
    pub create_time: Option<String>,
    /// 任务更新时间，如 `2023-07-28 11:36:00`。
    pub update_time: Option<String>,
    /// 任务状态。
    ///
    /// `1`：运行；`2`：停止；`3`：异常-找不到源日志主题；`4`：异常-找不到目标主题；
    /// `5`：访问权限问题；`6`：内部故障；`7`：其他故障。
    pub status: Option<u64>,
    /// 任务启用状态。`1`：开启；`2`：关闭。
    pub enable_flag: Option<u64>,
    /// 调度开始时间，毫秒级时间戳。
    pub process_start_time: Option<i64>,
    /// 调度周期，单位：分钟。
    pub process_period: Option<u64>,
    /// 执行延迟，单位：秒。
    pub process_delay: Option<u64>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
    /// YAML 配置文件名称。
    pub yaml_config_name: Option<String>,
    /// YAML 配置文件内容。
    pub yaml_content: Option<String>,
    /// YAML 文件子任务数量。
    pub sub_task_count: Option<u64>,
}
