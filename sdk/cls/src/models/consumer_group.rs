//! 统一消费（消费组）相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// `CreateConsumerGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126715>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateConsumerGroupRequest {
    /// 创建的消费组标识。支持字母、数字、下划线，不允许数字开头，长度限制 256。
    #[builder(into)]
    pub consumer_group: String,
    /// 消费者心跳超时时间，单位：秒。
    pub timeout: u64,
    /// 创建的消费组包含的日志主题列表。
    #[builder(into)]
    pub topics: Vec<String>,
    /// 日志集 ID（日志主题所属的日志集）。
    #[builder(into)]
    pub logset_id: String,
}

/// `CreateConsumerGroup` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126715>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateConsumerGroupResponse {
    /// 消费组标识。
    pub consumer_group: Option<String>,
}

/// `DeleteConsumerGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126714>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteConsumerGroupRequest {
    /// 需要删除的消费组标识。
    #[builder(into)]
    pub consumer_group: String,
    /// 日志集 ID。
    #[builder(into)]
    pub logset_id: String,
}

/// `ModifyConsumerGroup` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126711>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyConsumerGroupRequest {
    /// 更新的目标消费组标识。
    #[builder(into)]
    pub consumer_group: String,
    /// 消费者心跳超时时间，单位：秒。
    pub timeout: u64,
    /// 更新的消费组包含的日志主题列表。
    #[builder(into)]
    pub topics: Vec<String>,
    /// 日志集 ID（日志主题所属的日志集）。
    #[builder(into)]
    pub logset_id: String,
}

/// `DescribeConsumerGroups` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126713>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConsumerGroupsRequest {
    /// 日志集 ID（日志主题所属的日志集）。
    #[builder(into)]
    pub logset_id: String,
    /// 日志主题列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topics: Option<Vec<String>>,
}

/// `DescribeConsumerGroups` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126713>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConsumerGroupsResponse {
    /// 消费组详情列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub consumer_groups_info: Vec<ConsumerGroupInfo>,
}

/// `CommitConsumerOffsets` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126716>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CommitConsumerOffsetsRequest {
    /// 消费组标识。
    #[builder(into)]
    pub consumer_group: String,
    /// 消费机器名称。
    #[builder(into)]
    pub consumer: String,
    /// 日志集 ID。
    #[builder(into)]
    pub logset_id: String,
    /// 主题分区点位信息。
    #[builder(into)]
    pub topic_partition_offsets_info: Vec<TopicPartitionOffsetInfo>,
}

/// `DescribeConsumerOffsets` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126712>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeConsumerOffsetsRequest {
    /// 日志主题对应的消费组标识。
    #[builder(into)]
    pub consumer_group: String,
    /// 秒级时间戳，官方定义为字符串类型。
    #[builder(into)]
    pub from: String,
    /// 日志集 ID。
    #[builder(into)]
    pub logset_id: String,
    /// 日志主题 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 分区 ID，官方定义为字符串类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_id: Option<String>,
    /// 获取 offset 的方式。`0`：fetch_offset；`1`：list_offset。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset_type: Option<u64>,
}

/// `DescribeConsumerOffsets` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126712>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeConsumerOffsetsResponse {
    /// 消费组标识。
    pub consumer_group: Option<String>,
    /// 消费点位信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub topic_partition_offsets_info: Vec<TopicPartitionOffsetInfo>,
}

/// `SendConsumerHeartbeat` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126710>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SendConsumerHeartbeatRequest {
    /// 上报心跳的消费组标识。
    #[builder(into)]
    pub consumer_group: String,
    /// 上报心跳的消费者名称。支持字母、数字、下划线，不允许数字、`_` 开头，长度小于 256。
    #[builder(into)]
    pub consumer: String,
    /// 日志集 ID。
    #[builder(into)]
    pub logset_id: String,
    /// 主题分区信息。
    #[builder(into)]
    pub topic_partitions_info: Vec<TopicPartitionInfo>,
}

/// `SendConsumerHeartbeat` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/126710>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SendConsumerHeartbeatResponse {
    /// 日志主题对应的消费组标识。
    pub consumer_group: Option<String>,
    /// 分区信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub topic_partitions_info: Vec<TopicPartitionInfo>,
}

/// 消费组信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ConsumerGroupInfo {
    /// 消费组标识。
    pub consumer_group: Option<String>,
    /// 消费者心跳超时时间，单位：秒。
    pub timeout: Option<u64>,
    /// 日志主题列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub topics: Vec<String>,
}

/// 主题分区点位信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopicPartitionOffsetInfo {
    /// 日志主题 ID。
    #[serde(
        rename = "TopicID",
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    #[builder(into)]
    pub topic_id: String,
    /// 分区点位信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub partition_offsets: Vec<PartitionOffsetInfo>,
}

/// 分区点位信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PartitionOffsetInfo {
    /// 分区 ID。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub partition_id: u64,
    /// offset 点位。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<i64>,
}

/// 主题分区信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TopicPartitionInfo {
    /// 日志主题 ID。
    #[serde(
        rename = "TopicID",
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    #[builder(into)]
    pub topic_id: String,
    /// 分区 ID 列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub partitions: Vec<u64>,
}
