use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 每个存储桶最多 1000 条规则；PUT 为覆盖写。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "LifecycleConfiguration")]
pub struct LifecycleConfiguration {
    /// 生命周期规则列表
    #[serde(rename = "Rule", default)]
    pub rules: Vec<LifecycleRule>,
}

/// 单条生命周期规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleRule {
    /// 规则 ID（≤255 字符）
    #[builder(into)]
    #[serde(rename = "ID", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 对象筛选条件
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<LifecycleFilter>,

    /// 是否启用：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status")]
    pub status: String,

    /// 过期删除（当前版本）
    #[serde(
        rename = "Expiration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 过期规则
    pub expiration: Option<LifecycleExpiration>,

    /// 存储类型转换（可多条）
    #[builder(default)]
    #[serde(rename = "Transition", default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<LifecycleTransition>,

    /// 清理未完成分块上传
    #[serde(
        rename = "AbortIncompleteMultipartUpload",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 终止未完成分片上传
    pub abort_incomplete_multipart_upload: Option<AbortIncompleteMultipartUpload>,

    /// 非当前版本过期
    #[serde(
        rename = "NoncurrentVersionExpiration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 非当前版本过期规则
    pub noncurrent_version_expiration: Option<NoncurrentVersionExpiration>,

    /// 非当前版本转换（可多条）
    #[builder(default)]
    #[serde(
        rename = "NoncurrentVersionTransition",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 非当前版本转换规则
    pub noncurrent_version_transitions: Vec<NoncurrentVersionTransition>,
}

/// 生命周期对象筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleFilter {
    /// 仅匹配此前缀（与 [`and`](Self::and) / 单标签互斥场景见文档）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 单标签筛选
    #[serde(rename = "Tag", default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<LifecycleTag>,

    /// 组合筛选（前缀 + 多标签 / 对象大小等）
    #[serde(rename = "And", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<LifecycleAndOperator>,
}

/// 组合筛选条件
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleAndOperator {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "PrefixNotEquals",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 对象键前缀不等于该值
    pub prefix_not_equals: Option<String>,

    /// 对象大小必须大于该值（字节），且 ≥ 65536
    #[serde(
        rename = "ObjectSizeGreaterThan",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub object_size_greater_than: Option<i64>,

    /// 对象大小必须小于该值（字节），且 ≥ 65537
    #[serde(
        rename = "ObjectSizeLessThan",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub object_size_less_than: Option<i64>,

    /// 标签（最多 10 个）
    #[builder(default)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<LifecycleTag>,
}

/// 生命周期标签筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

/// 当前版本过期配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleExpiration {
    /// 指定日期（与 Days 互斥）
    #[builder(into)]
    #[serde(rename = "Date", default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,

    /// 最后修改后多少天过期（正整数，≤3650）
    #[serde(rename = "Days", default, skip_serializing_if = "Option::is_none")]
    pub days: Option<i32>,

    /// 是否删除无历史版本的删除标记
    #[serde(
        rename = "ExpiredObjectDeleteMarker",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否删除过期删除标记
    pub expired_object_delete_marker: Option<bool>,
}

/// 当前版本存储类型转换
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleTransition {
    /// 日期（ISO8601）
    #[builder(into)]
    #[serde(rename = "Date", default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,

    /// 最后修改后多少天转换（非负整数，≤3650）
    #[serde(rename = "Days", default, skip_serializing_if = "Option::is_none")]
    pub days: Option<i32>,

    /// 目标存储类型，如 `STANDARD_IA`、`ARCHIVE`
    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 存储类型
    pub storage_class: Option<String>,

    /// 基于访问时间的规则（与 Days 互斥）
    #[serde(
        rename = "AccessFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 访问频率
    pub access_frequency: Option<AccessFrequency>,
}

/// 基于访问时间（Atime）的沉降条件
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct AccessFrequency {
    /// 连续访问天数（≤365）
    #[serde(rename = "RecentDays")]
    pub recent_days: i32,

    /// 该天数内访问次数低于此值则沉降
    #[serde(rename = "AccessCountLessThan")]
    pub access_count_less_than: i32,
}

/// 清理未完成分块上传
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct AbortIncompleteMultipartUpload {
    /// 分块上传开始后多少天内必须完成
    #[serde(rename = "DaysAfterInitiation")]
    pub days_after_initiation: i32,
}

/// 非当前版本过期
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct NoncurrentVersionExpiration {
    #[serde(
        rename = "NoncurrentDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 非当前版本天数
    pub noncurrent_days: Option<i32>,
}

/// 非当前版本存储类型转换
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct NoncurrentVersionTransition {
    #[serde(
        rename = "NoncurrentDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 非当前版本天数
    pub noncurrent_days: Option<i32>,

    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 存储类型
    pub storage_class: Option<String>,

    #[serde(
        rename = "AccessFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 访问频率
    pub access_frequency: Option<AccessFrequency>,
}
