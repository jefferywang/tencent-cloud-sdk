//! 多个分组共用的数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 标签信息（一个标签键对应多个标签值）
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TagInfo {
    /// 标签键。
    #[builder(into)]
    pub tag_key: String,
    /// 标签值。
    #[builder(into)]
    pub tag_value: Vec<String>,
}

/// 标签信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TagInfoItem {
    /// 标签键。
    #[builder(into)]
    pub tag_key: String,
    /// 标签值。
    #[builder(into)]
    pub tag_value: String,
}

/// tag 信息单元
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TagInfoUnit {
    /// 标签键。
    pub tag_key: Option<String>,
    /// 标签值。
    pub tag_value: Option<String>,
}

/// 云盘版 RW 节点的配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReadWriteNode {
    /// RW 节点所在可用区。
    #[builder(into)]
    pub zone: String,
    /// 升级云盘版实例时，如果要调整只读节点可用区，需要指定节点 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_id: Option<String>,
}

/// 云盘版的 RO 节点配置
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReadonlyNode {
    /// 是否分布在随机可用区。传入 `YES` 表示随机可用区。否则使用 `zone` 指定的可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_random_zone: Option<String>,
    /// 指定该节点分布在哪个可用区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub zone: Option<String>,
    /// 升级云盘版实例时，如果要调整只读节点可用区，需要指定节点 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub node_id: Option<String>,
}

/// 云盘版的节点拓扑配置
///
/// 节点 ID 可通过 `DescribeDBInstances` 获取。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/15878>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ClusterTopology {
    /// RW 节点拓扑。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub read_write_node: Option<ReadWriteNode>,
    /// RO 节点拓扑。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub read_only_nodes: Option<Vec<ReadonlyNode>>,
}
