use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 源/目标桶均需已开启版本控制；PUT 为覆盖写，最多 1000 条规则。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ReplicationConfiguration")]
pub struct ReplicationConfiguration {
    /// 发起者身份，如 `qcs::cam::uin/100000000001:uin/100000000001`
    #[builder(into)]
    #[serde(rename = "Role")]
    pub role: String,

    /// 复制规则列表
    #[builder(default)]
    #[serde(rename = "Rule", default)]
    pub rules: Vec<ReplicationRule>,
}

/// 单条存储桶复制规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationRule {
    /// 规则 ID
    #[builder(into)]
    #[serde(rename = "ID", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 是否生效：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,

    /// 优先级（1–1000）；全部规则必须都带或都不带，值不可重复
    #[serde(rename = "Priority", default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,

    /// 对象前缀（可直接挂在 Rule 下）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 前缀 / 标签筛选
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<ReplicationFilter>,

    /// 目标存储桶
    #[serde(rename = "Destination")]
    pub destination: ReplicationDestination,

    /// 是否同步删除标记
    #[serde(
        rename = "DeleteMarkerReplication",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub delete_marker_replication: Option<ReplicationDeleteMarkerReplication>,

    /// 额外筛选条件（如是否复制 KMS 加密对象）
    #[serde(
        rename = "SourceSelectionCriteria",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_selection_criteria: Option<ReplicationSourceSelectionCriteria>,
}

/// 复制对象筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationFilter {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// 组合条件

    #[serde(rename = "And", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<ReplicationAndOperator>,
}

/// 复制组合筛选（前缀 + 多标签）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationAndOperator {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 最多 10 个；使用标签后删除标记同步须为 `Disabled`
    #[builder(default)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<ReplicationTag>,
}

/// 复制标签筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

/// 复制目标
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationDestination {
    /// 目标桶 QCS，如 `qcs::cos:ap-guangzhou::destinationbucket-1250000000`
    #[builder(into)]
    #[serde(rename = "Bucket")]
    pub bucket: String,

    /// 目标存储类型，如 `STANDARD`、`STANDARD_IA`
    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 存储类型
    pub storage_class: Option<String>,

    /// 复制 KMS 对象时的密钥配置
    #[serde(
        rename = "EncryptionConfiguration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub encryption_configuration: Option<ReplicationEncryptionConfiguration>,
}

/// 复制目标 KMS 配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationEncryptionConfiguration {
    /// KMS 密钥 ID
    #[builder(into)]
    #[serde(
        rename = "ReplicaKmsKeyID",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub replica_kms_key_id: Option<String>,
}

/// 是否同步删除标记
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationDeleteMarkerReplication {
    /// `Enabled` / `Disabled`，默认 `Enabled`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// 复制源对象额外条件
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationSourceSelectionCriteria {
    /// 是否复制 KMS 加密对象
    #[serde(
        rename = "SseKmsEncryptedObjects",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sse_kms_encrypted_objects: Option<ReplicationSseKmsEncryptedObjects>,
}

/// 是否复制 KMS 加密对象
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationSseKmsEncryptedObjects {
    /// `Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}
