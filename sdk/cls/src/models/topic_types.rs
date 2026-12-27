//! 主题、日志集、分区与索引相关的数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::Tag;

/// 自定义 KMS 密钥
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CustomKmsInfo {
    /// KMS 支持的地域，如 `ap-guangzhou`，详见密钥管理系统官方文档。
    #[builder(into)]
    pub kms_region: String,
    /// KMS 密钥 ID。
    #[builder(into)]
    pub kms_key_id: String,
}

/// 日志主题扩展信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopicExtendInfo {
    /// 日志主题免鉴权配置信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub anonymous_access: Option<AnonymousInfo>,
}

/// 免鉴权信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AnonymousInfo {
    /// 操作列表，支持 `trackLog`（JS/HTTP 上传日志）和 `realtimeProducer`（Kafka 协议上传日志）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub operations: Option<Vec<String>>,
    /// 条件列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub conditions: Option<Vec<ConditionInfo>>,
}

/// 免鉴权条件信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConditionInfo {
    /// 条件属性，目前只支持 `VpcID`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub attributes: Option<String>,
    /// 条件规则，`1`：等于，`2`：不等于。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub rule: Option<u64>,
    /// 对应条件属性的值。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub condition_value: Option<String>,
}

/// 主题基本信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopicInfo {
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 主题 ID。
    pub topic_id: Option<String>,
    /// 主题名称。
    pub topic_name: Option<String>,
    /// 主题分区个数。
    pub partition_count: Option<i64>,
    /// 主题是否开启索引（主题类型需为日志主题）。
    pub index: Option<bool>,
    /// 非空则表示创建该日志主题的服务方 Uin。
    pub assumer_uin: Option<u64>,
    /// 云产品标识，主题由其它云产品创建时，该字段会显示云产品名称，例如 CDN、TKE。
    pub assumer_name: Option<String>,
    /// 创建时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub create_time: Option<String>,
    /// 主题是否开启采集，`true`：开启采集，`false`：关闭采集。
    ///
    /// 创建日志主题时默认开启，可通过 `ModifyTopic` 修改。控制台目前不支持修改此参数。
    pub status: Option<bool>,
    /// 主题绑定的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 非空则表示创建该日志主题的服务方使用的角色。
    pub role_name: Option<String>,
    /// 该主题是否开启自动分裂。
    pub auto_split: Option<bool>,
    /// 若开启自动分裂，该主题能够允许的最大分区数。
    pub max_split_partitions: Option<i64>,
    /// 主题的存储类型。`hot`：标准存储，`cold`：低频存储。
    pub storage_type: Option<String>,
    /// 生命周期，单位天，可取值范围 1 至 3600。取值为 `3640` 时代表永久保存。
    pub period: Option<i64>,
    /// 云产品二级标识，日志主题由其它云产品创建时，会显示云产品名称及其日志类型的二级分类，例如 TKE-Audit、TKE-Event。
    ///
    /// 部分云产品仅有云产品标识（`assumer_name`），无该字段。
    pub sub_assumer_name: Option<String>,
    /// 主题描述。
    pub describes: Option<String>,
    /// 开启日志沉降后，标准存储的生命周期。`0` 为没有开启日志沉降。
    ///
    /// 标准存储为 `hot_period`，低频存储则为 `period` 减去 `hot_period`。主题类型需为日志主题。
    pub hot_period: Option<u64>,
    /// kms-cls 服务密钥 ID。
    ///
    /// `custom_kms_info` 为空时为系统默认密钥，不为空时为用户自定义密钥。
    pub key_id: Option<String>,
    /// 用户自定义 KMS 密钥信息。
    pub custom_kms_info: Option<CustomKmsInfo>,
    /// 主题类型。`0`：日志主题，`1`：指标主题。
    pub biz_type: Option<u64>,
    /// 免鉴权开关。`false`：关闭，`true`：开启。开启后将支持指定操作匿名访问该日志主题。
    pub is_web_tracking: Option<bool>,
    /// 日志主题扩展信息。
    pub extends: Option<TopicExtendInfo>,
    /// 异步迁移任务 ID。
    #[serde(rename = "TopicAsyncTaskID")]
    pub topic_async_task_id: Option<String>,
    /// 异步迁移状态。`1`：进行中，`2`：已完成，`3`：失败，`4`：已取消。
    pub migration_status: Option<u64>,
    /// 异步迁移完成后，预计生效日期，格式：`yyyy-MM-dd HH:mm:ss`。
    pub effective_date: Option<String>,
    /// 是否开启记录公网来源 IP 和服务端接收时间。
    pub is_source_from: Option<bool>,
    /// 当前计费模式。
    ///
    /// - `0`：按使用功能计费
    /// - `1`：按原始日志量计费（目前仅面向少部分客户支持）
    pub billing_mode: Option<u64>,
    /// 如果有异步任务，任务成功后的新计费模式。
    ///
    /// - `0`：按使用功能计费
    /// - `1`：按原始日志量计费（目前仅面向少部分客户支持）
    pub new_billing_mode: Option<u64>,
    /// 是否开启查询记录日志。
    pub enable_cls_audit_log: Option<bool>,
}

/// 日志集相关信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LogsetInfo {
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 日志集名称。
    pub logset_name: Option<String>,
    /// 创建时间，格式：`YYYY-MM-DD HH:MM:SS`。
    pub create_time: Option<String>,
    /// 非空则表示创建该日志集的服务方 Uin。
    pub assumer_uin: Option<u64>,
    /// 云产品标识，日志集由其它云产品创建时，该字段会显示云产品名称，例如 CDN、TKE。
    pub assumer_name: Option<String>,
    /// 日志集绑定的标签。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tag>,
    /// 日志集下日志主题的数目。
    pub topic_count: Option<i64>,
    /// 若 `assumer_name` 非空，则表示创建该日志集的服务方角色。
    pub role_name: Option<String>,
    /// 日志集下指标主题的数目。
    pub metric_topic_count: Option<i64>,
}

/// 日志主题分区信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PartitionInfo {
    /// 分区 ID。
    pub partition_id: Option<i64>,
    /// 分区的状态，`readwrite` 或者 `readonly`。
    pub status: Option<String>,
    /// 分区哈希键起始 key。
    pub inclusive_begin_key: Option<String>,
    /// 分区哈希键结束 key。
    pub exclusive_end_key: Option<String>,
    /// 分区创建时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub create_time: Option<String>,
    /// 只读分区数据停止写入时间，格式：`yyyy-MM-dd HH:mm:ss`。
    pub last_write_time: Option<String>,
}

/// 索引规则
///
/// `full_text`、`key_value`、`tag` 参数必须输入一个有效参数。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleInfo {
    /// 全文索引配置，为空时代表未开启全文索引。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub full_text: Option<FullTextInfo>,
    /// 键值索引配置，为空时代表未开启键值索引。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_value: Option<RuleKeyValueInfo>,
    /// 元字段索引配置，为空时代表未开启元字段索引。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tag: Option<RuleTagInfo>,
    /// 键值索引自动配置，为空时代表未开启该功能。
    ///
    /// 启用后自动将日志内的字段添加到键值索引中，包括日志中后续新增的字段。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dynamic_index: Option<DynamicIndex>,
}

/// 全文索引配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FullTextInfo {
    /// 是否大小写敏感。
    pub case_sensitive: bool,
    /// 全文索引的分词符，其中的每个字符代表一个分词符。仅支持英文符号、`\n\t\r` 及转义符 `\`。
    #[builder(into)]
    pub tokenizer: String,
    /// 是否包含中文。
    #[serde(rename = "ContainZH", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contain_zh: Option<bool>,
}

/// 键值索引配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleKeyValueInfo {
    /// 是否大小写敏感。
    pub case_sensitive: bool,
    /// 需要建立索引的键值对信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_values: Option<Vec<KeyValueInfo>>,
}

/// 元字段索引配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RuleTagInfo {
    /// 是否大小写敏感。
    pub case_sensitive: bool,
    /// 元字段索引配置中的字段信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub key_values: Vec<KeyValueInfo>,
}

/// 键值索引自动配置
///
/// 启用后自动将日志内的字段添加到键值索引中，包括日志中后续新增的字段。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DynamicIndex {
    /// 键值索引自动配置开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<bool>,
    /// 索引的分词符，其中的每个字符代表一个分词符。仅支持英文符号、`\n\t\r` 及转义符 `\`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tokenizer: Option<String>,
}

/// 键值或者元字段索引的字段信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KeyValueInfo {
    /// 需要配置键值或者元字段索引的字段名称，仅支持字母、数字、下划线和 `-./@`，且不能以下划线开头。
    ///
    /// - 元字段（tag）的 Key 无需额外添加 `__TAG__.` 前缀，与上传日志时对应的字段 Key 一致即可
    /// - 键值索引及元字段索引中的 Key 总数不能超过 300
    /// - Key 的层级不能超过 10 层，例如 `a.b.c.d.e.f.g.h.j.k`
    /// - 不允许同时包含 JSON 父子级字段，例如 `a` 及 `a.b`
    #[builder(into)]
    pub key: String,
    /// 字段的索引描述信息。
    pub value: ValueInfo,
}

/// 需要开启键值索引的字段的索引描述信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ValueInfo {
    /// 字段类型，支持 `long`、`text`、`double`、`json`。
    ///
    /// `json` 类型目前仅部分用户或日志主题支持，如需使用需联系官方开启白名单。
    #[serde(rename = "Type")]
    #[builder(into)]
    pub r#type: String,
    /// 字段的分词符，其中的每个字符代表一个分词符。仅支持英文符号、`\n\t\r` 及转义符 `\`。
    ///
    /// `long` 及 `double` 类型字段需为空。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tokenizer: Option<String>,
    /// 字段是否开启分析功能。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sql_flag: Option<bool>,
    /// 是否包含中文，`long` 及 `double` 类型字段需为 `false`。
    #[serde(rename = "ContainZH", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contain_zh: Option<bool>,
    /// 字段别名。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias: Option<String>,
    /// 仅为子节点开启索引，本字段不开启。仅 `json` 类型字段可配置该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub open_index_for_child_only: Option<bool>,
    /// JSON 子节点列表。仅 `json` 类型字段可配置该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub child_node: Option<Vec<KeyValueInfo>>,
}

/// 索引重建任务信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RebuildIndexTaskInfo {
    /// 索引重建任务 ID。
    pub task_id: Option<String>,
    /// 索引重建任务当前状态。
    ///
    /// - `0`：索引重建任务已创建
    /// - `1`：创建索引重建资源
    /// - `2`：索引重建资源创建完成
    /// - `3`：重建中
    /// - `4`：暂停
    /// - `5`：重建索引成功
    /// - `6`：重建成功（可检索）
    /// - `7`：重建失败
    /// - `8`：撤销
    /// - `9`：删除元数据和索引
    pub status: Option<i64>,
    /// 重建任务开始时间戳。
    pub start_time: Option<i64>,
    /// 重建任务结束时间戳。
    pub end_time: Option<i64>,
    /// 重投预估剩余时间，单位秒。
    pub remain_time: Option<i64>,
    /// 重建任务创建时间戳。
    pub create_time: Option<i64>,
    /// 重投完成度，百分比。
    pub progress: Option<f64>,
    /// 重建任务更新时间。
    pub update_time: Option<i64>,
    /// 附加状态描述信息（目前仅描述失败时失败原因）。
    pub status_message: Option<String>,
}
