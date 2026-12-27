//! Kafka 协议消费与投递 CKafka 任务相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::Filter;

/// `OpenKafkaConsumer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72339>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OpenKafkaConsumerRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub from_topic_id: String,
    /// 压缩方式，默认 `0`。`0`：NONE；`2`：SNAPPY；`3`：LZ4。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compression: Option<u64>,
    /// Kafka 协议消费数据格式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub consumer_content: Option<KafkaConsumerContent>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启（默认）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 外网消费开关，默认开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_internet_consume: Option<bool>,
    /// 内网消费开关，默认开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_intranet_consume: Option<bool>,
    /// 消费范围类型。`0`：最新（默认）；`1`：历史 + 最新。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scope_type: Option<u64>,
}

/// `OpenKafkaConsumer` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72339>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OpenKafkaConsumerResponse {
    /// KafkaConsumer 消费时使用的 Topic 参数。
    #[serde(rename = "TopicID")]
    pub topic_id: Option<String>,
}

/// `CloseKafkaConsumer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/72340>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloseKafkaConsumerRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub from_topic_id: String,
}

/// `ModifyKafkaConsumer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95720>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyKafkaConsumerRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub from_topic_id: String,
    /// 压缩方式。`0`：不压缩；`2`：使用 Snappy 压缩；`3`：使用 LZ4 压缩。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compression: Option<u64>,
    /// Kafka 协议消费数据格式。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub consumer_content: Option<KafkaConsumerContent>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub has_services_log: Option<u64>,
    /// 外网消费开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_internet_consume: Option<bool>,
    /// 内网消费开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_intranet_consume: Option<bool>,
    /// 消费范围类型。`0`：最新；`1`：历史 + 最新。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scope_type: Option<u64>,
}

/// `DescribeKafkaConsumer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95719>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKafkaConsumerRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub from_topic_id: String,
}

/// `DescribeKafkaConsumer` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/95719>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeKafkaConsumerResponse {
    /// Kafka 协议消费是否打开。
    pub status: Option<bool>,
    /// KafkaConsumer 消费时使用的 Topic 参数。
    #[serde(rename = "TopicID")]
    pub topic_id: Option<String>,
    /// 压缩方式。`0`：NONE；`2`：SNAPPY；`3`：LZ4。
    pub compression: Option<u64>,
    /// Kafka 协议消费数据格式。
    pub consumer_content: Option<KafkaConsumerContent>,
    /// 是否开启投递服务日志。`1`：关闭；`2`：开启。
    pub has_services_log: Option<u64>,
    /// 外网消费开关。
    pub enable_internet_consume: Option<bool>,
    /// 内网消费开关。
    pub enable_intranet_consume: Option<bool>,
    /// 消费范围类型。`0`：最新；`1`：历史 + 最新。
    pub scope_type: Option<u64>,
}

/// `DescribeKafkaConsumerGroupDetail` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/123312>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKafkaConsumerGroupDetailRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 消费组名称。
    #[builder(into)]
    pub group: String,
}

/// `DescribeKafkaConsumerGroupDetail` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/123312>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeKafkaConsumerGroupDetailResponse {
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 消费组名称。
    pub group: Option<String>,
    /// 消费组信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub partition_infos: Vec<GroupPartitionInfo>,
    /// 消费组状态。
    ///
    /// - `Empty`：组内没有成员，但存在已提交的偏移量
    /// - `Dead`：组内没有成员，且没有已提交的偏移量
    /// - `Stable`：组内成员正常消费，分区分配平衡
    /// - `PreparingRebalance`、`CompletingRebalance`：组正在准备重新平衡，有新成员加入或现有成员离开
    pub state: Option<String>,
}

/// `DescribeKafkaConsumerGroupList` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/123311>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKafkaConsumerGroupListRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 过滤条件。`group`：按照消费组名称过滤。
    ///
    /// 每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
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

/// `DescribeKafkaConsumerGroupList` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/123311>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeKafkaConsumerGroupListResponse {
    /// 日志主题名称。
    pub topic_name: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 总个数。
    pub total: Option<u64>,
    /// 消费组信息列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub groups: Vec<ConsumerGroup>,
}

/// `ModifyKafkaConsumerGroupOffset` 请求参数
///
/// 官方文档的输入参数表未列出业务参数。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/123310>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyKafkaConsumerGroupOffsetRequest {}

/// `ModifyKafkaConsumerGroupOffset` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/123310>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyKafkaConsumerGroupOffsetResponse {
    /// 状态码。`0`：成功；`-1`：失败。
    pub code: Option<i64>,
}

/// `DescribeKafkaConsumerPreview` 请求参数
///
/// 官方文档的输入、输出参数表均未列出业务字段。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126751>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKafkaConsumerPreviewRequest {}

/// `DescribeKafkaConsumerTopics` 请求参数
///
/// 官方文档的输入、输出参数表均未列出业务字段。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126750>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKafkaConsumerTopicsRequest {}

/// `CreateConsumer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/66228>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateConsumerRequest {
    /// 投递任务绑定的日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 是否投递日志的元数据信息，默认为 `true`。为 `true` 时 `content` 有效，为 `false` 时无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub need_content: Option<bool>,
    /// 如果需要投递元数据信息，元数据信息的描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<ConsumerContent>,
    /// CKafka 的描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ckafka: Option<Ckafka>,
    /// 投递时压缩方式。`0`：NONE；`2`：SNAPPY；`3`：LZ4。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compression: Option<u64>,
    /// 角色访问描述名，如 `qcs::cam::uin/${uin}:roleName/xxxtest`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
    /// 外部 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external_id: Option<String>,
    /// 高级配置项。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub advanced_config: Option<AdvancedConsumerConfiguration>,
    /// 日志预过滤，对写入 CKafka 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
}

/// `DeleteConsumer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/66227>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteConsumerRequest {
    /// 投递任务绑定的日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `ModifyConsumer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/66225>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyConsumerRequest {
    /// 投递任务绑定的日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 投递任务是否生效，默认不生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub effective: Option<bool>,
    /// 是否投递日志的元数据信息，默认为 `true`。为 `true` 时 `content` 有效，为 `false` 时无效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub need_content: Option<bool>,
    /// 如果需要投递元数据信息，元数据信息的描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<ConsumerContent>,
    /// CKafka 的描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ckafka: Option<Ckafka>,
    /// 投递时压缩方式。`0`：NONE；`2`：SNAPPY；`3`：LZ4。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub compression: Option<u64>,
    /// 角色访问描述名，如 `qcs::cam::uin/${uin}:roleName/xxxtest`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub role_arn: Option<String>,
    /// 外部 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub external_id: Option<String>,
    /// 高级配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub advanced_config: Option<AdvancedConsumerConfiguration>,
    /// 日志预过滤，对写入 CKafka 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dsl_filter: Option<String>,
}

/// `DescribeConsumer` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/66226>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConsumerRequest {
    /// 投递任务绑定的日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribeConsumer` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/66226>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConsumerResponse {
    /// 投递任务是否生效。
    pub effective: Option<bool>,
    /// 是否投递日志的元数据信息。
    pub need_content: Option<bool>,
    /// 如果需要投递元数据信息，元数据信息的描述。
    pub content: Option<ConsumerContent>,
    /// CKafka 的描述。
    pub ckafka: Option<Ckafka>,
    /// 压缩方式。`0`：NONE；`2`：SNAPPY；`3`：LZ4。
    pub compression: Option<u64>,
    /// 任务创建时间，毫秒级时间戳。
    pub create_time: Option<i64>,
    /// 角色访问描述名。
    pub role_arn: Option<String>,
    /// 外部 ID。
    pub external_id: Option<String>,
    /// 任务运行状态。`0`：停止；`1`：运行中；`2`：异常。
    pub task_status: Option<u64>,
    /// 高级配置。
    pub advanced_config: Option<AdvancedConsumerConfiguration>,
    /// 日志预过滤，对写入 CKafka 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter")]
    pub dsl_filter: Option<String>,
}

/// `DescribeConsumers` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126736>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConsumersRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `consumerId`：按照投递规则 ID 过滤
    /// - `topicId`：按照日志主题过滤
    /// - `taskStatus`：按照任务运行状态过滤。`0`：停止；`1`：运行中；`2`：异常
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页的限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeConsumers` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126736>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConsumersResponse {
    /// 投递规则列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub consumers: Vec<ConsumerInfo>,
    /// 本次查询获取到的总数。
    pub total_count: Option<u64>,
}

/// `DescribeConsumerPreview` 请求参数
///
/// 官方文档的输入、输出参数表均未列出业务字段。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126737>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConsumerPreviewRequest {}

/// Kafka 协议消费内容
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KafkaConsumerContent {
    /// 消费数据格式。`0`：原始内容；`1`：JSON。
    pub format: u64,
    /// 是否投递 TAG 信息。`format` 为 `0` 时，此字段不需要赋值。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(default)]
    pub enable_tag: bool,
    /// 元数据信息列表，可选值为 `SOURCE`、`FILENAME`、`TIMESTAMP`、`HOSTNAME`、`PKGID`。
    ///
    /// `format` 为 `0` 时，此字段不需要赋值。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into, default)]
    pub meta_fields: Vec<String>,
    /// TAG 数据处理方式。`1`：不平铺（默认值）；`2`：平铺。
    ///
    /// 以 `{"TAG":{"fieldA":200}}` 为例，平铺后为 `{"TAG.fieldA":200}`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_transaction: Option<u64>,
    /// 消费数据 JSON 格式。`1`：不转义（默认格式），和原始日志一致；`2`：转义，嵌套对象以字符串形式投递。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub json_type: Option<u64>,
    /// 数值类型自动转换开关，默认 `false`。
    ///
    /// 为 `true` 时，JSON 第一层级 value 中的数字字符串（如 `"123"`）会被自动转换为数值类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_convert_number: Option<bool>,
}

/// Kafka 协议消费组分区信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GroupPartitionInfo {
    /// 分区 ID。
    pub partition_id: Option<u64>,
    /// 分区最新数据时间戳，单位：s。
    pub commit_timestamp: Option<i64>,
    /// 消费者。
    pub consumer: Option<String>,
}

/// Kafka 协议消费组信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConsumerGroup {
    /// 消费组名称。
    pub group: Option<String>,
    /// 消费组状态。
    ///
    /// - `Empty`：组内没有成员，但存在已提交的偏移量
    /// - `Dead`：组内没有成员，且没有已提交的偏移量
    /// - `Stable`：组内成员正常消费，分区分配平衡
    /// - `PreparingRebalance`、`CompletingRebalance`：组正在准备重新平衡，有新成员加入或现有成员离开
    pub state: Option<String>,
    /// 分区分配策略均衡算法名称。
    ///
    /// 常见算法：`range`（按分区范围分配）、`roundrobin`（轮询式分配）、`sticky`（粘性分配）。
    pub protocol_name: Option<String>,
}

/// 投递任务的元数据内容
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConsumerContent {
    /// 是否投递 TAG 信息。
    pub enable_tag: bool,
    /// 需要投递的元数据列表，目前仅支持 `SOURCE`、`FILENAME`、`TIMESTAMP`、`HOSTNAME` 和 `PKGID`。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub meta_fields: Vec<String>,
    /// TAG 信息是否不做 JSON 平铺，`enable_tag` 为 `true` 时必填。
    ///
    /// - `true`：不平铺，如 `{"TAG":{"fieldA":200}}`
    /// - `false`：平铺，如 `{"TAG.fieldA":200}`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag_json_not_tiled: Option<bool>,
    /// 投递时间戳精度。`1`：秒（默认）；`2`：毫秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub timestamp_accuracy: Option<u64>,
    /// 投递 JSON 格式。`0`：转义，嵌套对象以字符串形式投递；`1`：和原始日志一致，不转义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub json_type: Option<u64>,
    /// 数值类型自动转换开关，默认 `false`。
    ///
    /// 为 `true` 时，JSON 第一层级 value 中的数字字符串（如 `"123"`）会被自动转换为数值类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_convert_number: Option<bool>,
}

/// 需要投递到的 CKafka 信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Ckafka {
    /// CKafka 的 InstanceId。
    #[builder(into)]
    pub instance_id: String,
    /// CKafka 的 TopicName。
    #[builder(into)]
    pub topic_name: String,
    /// CKafka 的 Vip。通过角色 ARN 方式创建投递任务时可为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vip: Option<String>,
    /// CKafka 的 Vport。通过角色 ARN 方式创建投递任务时可为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub vport: Option<String>,
    /// CKafka 的 InstanceName。通过角色 ARN 方式创建投递任务时可为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_name: Option<String>,
    /// CKafka 的 TopicId。通过角色 ARN 方式创建投递任务时可为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
}

/// 投递 CKafka 高级配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AdvancedConsumerConfiguration {
    /// CKafka 分区 hash 状态，默认 `false`。
    ///
    /// 为 `true` 时，字段 hash 值相等的信息投递到同一个 CKafka 分区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_hash_status: Option<bool>,
    /// 需要计算 hash 的字段列表，最大支持 5 个字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_fields: Option<Vec<String>>,
}

/// 投递 CKafka 规则
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConsumerInfo {
    /// 投递规则 ID。
    pub consumer_id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 投递任务是否生效。
    pub effective: Option<bool>,
    /// CKafka 的描述。
    pub ckafka: Option<Ckafka>,
    /// 是否投递日志的元数据信息。
    pub need_content: Option<bool>,
    /// 如果需要投递元数据信息，元数据信息的描述。
    pub content: Option<ConsumerContent>,
    /// 压缩方式。`0`：NONE；`2`：SNAPPY；`3`：LZ4。
    pub compression: Option<u64>,
    /// 投递任务创建时间，毫秒级时间戳。
    pub create_time: Option<i64>,
    /// 角色访问描述名。
    pub role_arn: Option<String>,
    /// 外部 ID。
    pub external_id: Option<String>,
    /// 任务运行状态。`0`：停止；`1`：运行中；`2`：异常。
    pub task_status: Option<u64>,
    /// 高级配置。
    pub advanced_config: Option<AdvancedConsumerConfiguration>,
    /// 日志预过滤，对写入 CKafka 的原始数据进行预过滤处理。
    #[serde(rename = "DSLFilter")]
    pub dsl_filter: Option<String>,
}
