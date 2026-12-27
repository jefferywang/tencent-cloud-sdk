//! 主题管理与主题分区（已废弃）相关接口的请求与响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{Filter, Tag};
use super::topic_types::{CustomKmsInfo, PartitionInfo, TopicExtendInfo, TopicInfo};

/// `CreateTopic` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56456>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateTopicRequest {
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[builder(into)]
    pub logset_id: String,
    /// 主题名称。
    ///
    /// 不能为空字符串，不能包含字符 `/`，不能使用以下名称：`cls_service_log`、`loglistener_status`、
    /// `loglistener_alarm`、`loglistener_business`、`cls_service_metric`。
    #[builder(into)]
    pub topic_name: String,
    /// 主题分区个数。默认创建 1 个，最大支持创建 10 个分区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_count: Option<i64>,
    /// 标签描述列表，通过指定该参数可以同时绑定标签到相应的主题。
    ///
    /// 最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 是否开启自动分裂，默认值为 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_split: Option<bool>,
    /// 开启自动分裂后，每个主题能够允许的最大分区数，默认值为 `50`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_split_partitions: Option<i64>,
    /// 日志主题的存储类型，可选值 `hot`（标准存储）、`cold`（低频存储），默认为 `hot`。指标主题不支持该配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_type: Option<String>,
    /// 存储时间，单位天。取值为 `3640` 时代表永久保存。
    ///
    /// - 日志主题接入标准存储：支持 1 至 3600 天
    /// - 日志主题接入低频存储：支持 7 至 3600 天
    /// - 指标主题：支持 1 至 3600 天
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub period: Option<i64>,
    /// 主题描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub describes: Option<String>,
    /// 日志沉降。仅在 `storage_type` 为 `hot` 时生效，指标主题不支持该配置。
    ///
    /// - `0`：关闭日志沉降
    /// - 非 `0`：开启日志沉降后标准存储的天数，需要大于等于 7，且小于 `period`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hot_period: Option<u64>,
    /// 加密相关参数。支持加密地域并且开白用户可以传此参数，其他场景不能传递该参数。
    ///
    /// - `0` 或者不传：不加密
    /// - `1`：kms-cls 云产品密钥加密
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encryption: Option<u64>,
    /// 用户自定义 KMS 密钥信息；为空则使用默认密钥（别名 KMS-CLS）。当 `encryption` 为 `1` 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_kms_info: Option<CustomKmsInfo>,
    /// 主题类型。`0`：日志主题（默认值），`1`：指标主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub biz_type: Option<u64>,
    /// 主题自定义 ID，格式为：用户自定义部分-用户 APPID。未填写该参数时将自动生成 ID。
    ///
    /// 用户自定义部分仅支持小写字母、数字和 `-`，且不能以 `-` 开头和结尾，长度为 3 至 40 字符。
    /// 尾部需要使用 `-` 拼接用户 APPID。如果指定该字段，需保证全地域唯一。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 免鉴权开关，默认为 `false`。开启后将支持指定操作匿名访问该日志主题。指标主题不支持该配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_web_tracking: Option<bool>,
    /// 主题扩展信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extends: Option<TopicExtendInfo>,
    /// 开启记录公网来源 IP 和服务端接收时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_source_from: Option<bool>,
    /// 计费模式，默认值 `0`。
    ///
    /// - `0`：按使用功能计费
    /// - `1`：按原始日志量计费（目前仅面向少部分客户支持）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub billing_mode: Option<u64>,
}

/// `CreateTopic` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56456>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateTopicResponse {
    /// 主题 ID。
    pub topic_id: Option<String>,
}

/// `ModifyTopic` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56453>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyTopicRequest {
    /// 主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 主题名称。
    ///
    /// 不能为空字符串，不能包含字符 `/`，不能使用以下名称：`cls_service_log`、`loglistener_status`、
    /// `loglistener_alarm`、`loglistener_business`、`cls_service_metric`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_name: Option<String>,
    /// 标签描述列表，通过指定该参数可以同时绑定标签到相应的主题。
    ///
    /// 最大支持 10 个标签键值对，并且不能有重复的键值对。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 主题是否开启采集，`true`：开启采集，`false`：关闭采集。控制台目前不支持修改此参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<bool>,
    /// 是否开启自动分裂。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_split: Option<bool>,
    /// 若开启最大分裂，该主题能够允许的最大分区数。默认为 `50`，必须为正数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_split_partitions: Option<i64>,
    /// 生命周期，单位天。标准存储取值范围 1 至 3600，低频存储取值范围 7 至 3600。取值为 `3640` 时代表永久保存。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub period: Option<i64>,
    /// 存储类型：`cold` 低频存储，`hot` 标准存储。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_type: Option<String>,
    /// 主题描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub describes: Option<String>,
    /// 日志沉降。仅在 `storage_type` 为 `hot` 时生效，指标主题不支持该配置。
    ///
    /// - `0`：关闭日志沉降
    /// - 非 `0`：开启日志沉降后标准存储的天数，需要大于等于 7，且小于 `period`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hot_period: Option<u64>,
    /// 免鉴权开关。`false`：关闭，`true`：开启。开启后将支持指定操作匿名访问该日志主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_web_tracking: Option<bool>,
    /// 主题扩展信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extends: Option<TopicExtendInfo>,
    /// 主题分区数量，默认为 `1`。
    ///
    /// - 当输入值小于等于 0 时，系统自动调整为 1
    /// - 未传 `max_split_partitions` 时，需要小于等于 50
    /// - 传递了 `max_split_partitions` 时，需要小于等于 `max_split_partitions`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_count: Option<i64>,
    /// 取消切换存储任务的 ID。通过 `DescribeTopics` 返回的 `TopicAsyncTaskID` 字段获取。
    #[serde(
        rename = "CancelTopicAsyncTaskID",
        skip_serializing_if = "Option::is_none"
    )]
    #[builder(into)]
    pub cancel_topic_async_task_id: Option<String>,
    /// 加密相关参数。支持加密地域并且开白用户可以传此参数，其他场景不能传递该参数。
    ///
    /// 只支持传入 `1`：kms-cls 云产品密钥加密。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encryption: Option<u64>,
    /// 用户自定义 KMS 密钥信息；为空则使用默认密钥（别名 KMS-CLS）。当 `encryption` 为 `1` 时生效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_kms_info: Option<CustomKmsInfo>,
    /// 开启记录公网来源 IP 和服务端接收时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_source_from: Option<bool>,
    /// 计费模式，默认值 `0`。
    ///
    /// - `0`：按使用功能计费
    /// - `1`：按原始日志量计费（目前仅面向少部分客户支持）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub billing_mode: Option<u64>,
}

/// `DeleteTopic` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56455>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteTopicRequest {
    /// 主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribeTopics` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56454>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeTopicsRequest {
    /// 过滤条件。每次请求的 `Filters` 上限为 10，`Filter.Values` 上限为 100。
    ///
    /// - `topicName`：按主题名称过滤，默认为模糊匹配，可用 `precise_search` 设置为精确匹配
    /// - `logsetName`：按日志集名称过滤，默认为模糊匹配，可用 `precise_search` 设置为精确匹配
    /// - `topicId`：按主题 ID 过滤
    /// - `logsetId`：按日志集 ID 过滤，可通过 `DescribeLogsets` 查询
    /// - `tagKey`：按标签键过滤
    /// - `tag:tagKey`：按标签键值对过滤，`tagKey` 使用具体的标签键进行替换，例如 `tag:exampleKey`
    /// - `storageType`：按主题的存储类型过滤，可选值 `hot`（标准存储）、`cold`（低频存储）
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
    /// 控制 `filters` 相关字段是否为精确匹配。
    ///
    /// - `0`：默认值，`topicName` 和 `logsetName` 模糊匹配
    /// - `1`：`topicName` 精确匹配
    /// - `2`：`logsetName` 精确匹配
    /// - `3`：`topicName` 和 `logsetName` 都精确匹配
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub precise_search: Option<u64>,
    /// 主题类型。`0`：日志主题（默认值），`1`：指标主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub biz_type: Option<u64>,
}

/// `DescribeTopics` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56454>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeTopicsResponse {
    /// 主题列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub topics: Vec<TopicInfo>,
    /// 总数目。
    pub total_count: Option<u64>,
}

/// `DescribePartitions` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56470>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePartitionsRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
}

/// `DescribePartitions` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56470>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePartitionsResponse {
    /// 分区列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub partitions: Vec<PartitionInfo>,
}

/// `SplitPartition` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56468>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SplitPartitionRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 待分裂分区 ID。通过 `DescribePartitions` 获取。
    pub partition_id: i64,
    /// 分区切分的哈希 key 的位置，只在 `number` 为 `2` 时有意义。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub split_key: Option<String>,
    /// 分区分裂个数，默认等于 `2`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub number: Option<i64>,
}

/// `SplitPartition` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56468>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SplitPartitionResponse {
    /// 分裂结果集。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub partitions: Vec<PartitionInfo>,
}

/// `MergePartition` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56469>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MergePartitionRequest {
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[builder(into)]
    pub topic_id: String,
    /// 合并的分区 ID。通过 `DescribePartitions` 获取。
    ///
    /// 该分区与下一个分区（`InclusiveBeginKey` 等于本分区 `ExclusiveEndKey`）会被置为只读，再新建一个读写分区。
    ///
    /// - 入参分区及其下一个分区都必须是读写分区（`readwrite`）
    /// - 入参分区不能是最后一个分区（`ExclusiveEndKey` 不能是 `ffffffffffffffffffffffffffffffff`）
    /// - 主题的分区数量有限制（默认 50 个），合并之后不能超过最大分区数
    pub partition_id: i64,
}

/// `MergePartition` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56469>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MergePartitionResponse {
    /// 合并结果集。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub partitions: Vec<PartitionInfo>,
}
