use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::{CosOptions, FromHttpResponse};

/// 一次性清单（POST）不得携带这两项。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "InventoryConfiguration")]
pub struct InventoryConfiguration {
    /// 清单任务名称，与查询参数 `id` 对应
    #[builder(into)]
    #[serde(rename = "Id")]
    pub id: String,

    /// 是否启用；周期性清单必填，一次性清单禁止携带
    #[serde(rename = "IsEnabled", default, skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,

    /// 结果投递目标
    #[serde(rename = "Destination")]
    pub destination: InventoryDestination,

    /// 执行周期；周期性清单必填，一次性清单禁止携带
    #[serde(rename = "Schedule", default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<InventorySchedule>,

    /// 对象筛选条件
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<InventoryFilter>,

    /// 是否包含对象版本：`All` / `Current`
    #[builder(into)]
    #[serde(rename = "IncludedObjectVersions")]
    pub included_object_versions: String,

    /// 清单结果可选字段
    #[serde(
        rename = "OptionalFields",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub optional_fields: Option<InventoryOptionalFields>,
}

/// 清单结果投递目标
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryDestination {
    /// COS 存储桶投递配置
    #[serde(rename = "COSBucketDestination")]
    pub cos_bucket_destination: InventoryCosBucketDestination,
}

/// 清单结果存放的 COS 存储桶信息
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryCosBucketDestination {
    /// 结果文件格式，如 `CSV`
    #[builder(into)]
    #[serde(rename = "Format")]
    pub format: String,

    /// 目标桶所有者 UIN
    #[builder(into)]
    #[serde(rename = "AccountId", default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    /// 目标桶，六段式 QCS，如 `qcs::cos:ap-guangzhou::examplebucket-1250000000`
    #[builder(into)]
    #[serde(rename = "Bucket")]
    pub bucket: String,

    /// 结果文件前缀（COS 会自动在其后追加 `/`）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 服务端加密选项
    #[serde(
        rename = "Encryption",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub encryption: Option<InventoryEncryption>,
}

/// 清单结果加密配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryEncryption {
    /// COS 托管密钥加密（SSE-COS），空节点即可
    #[serde(rename = "SSE-COS", default, skip_serializing_if = "Option::is_none")]
    pub sse_cos: Option<InventorySseCos>,
}

/// SSE-COS 空节点
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InventorySseCos {}

/// 清单任务周期
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventorySchedule {
    /// `Daily` / `Weekly` / `Monthly`
    #[builder(into)]
    #[serde(rename = "Frequency")]
    pub frequency: String,

    /// 按月产出时的日期（1–28）
    #[serde(
        rename = "MonthlyDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_date: Option<i32>,
}

/// 清单对象筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryFilter {
    /// 对象前缀（无标签时直接放在 Filter 下）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 前缀 + 标签组合筛选
    #[serde(rename = "And", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<InventoryAndOperator>,

    /// 对象创建时间范围
    #[serde(rename = "Period", default, skip_serializing_if = "Option::is_none")]
    pub period: Option<InventoryPeriod>,
}

/// 清单组合筛选（前缀 + 标签）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryAndOperator {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// 标签列表

    #[builder(default)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<InventoryTag>,
}

/// 清单标签筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

/// 清单对象创建时间范围（秒级时间戳）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryPeriod {
    /// 开始时间
    #[builder(into)]
    #[serde(rename = "StartTime", default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// 结束时间

    #[builder(into)]
    #[serde(rename = "EndTime", default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
}

/// 清单结果可选字段列表
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryOptionalFields {
    /// 如 `Size`、`ETag`、`Tag`、`x-cos-meta-*`
    #[builder(default)]
    #[serde(rename = "Field", default)]
    pub fields: Vec<String>,
}

/// List Bucket Inventory Configurations 请求选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ListInventoryOptions {
    /// 分页标记（上一页返回的 `NextContinuationToken`）
    #[builder(into)]
    #[cos(query = "continuation-token")]
    pub continuation_token: Option<String>,
}

/// List Bucket Inventory Configurations 响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/33706>
///
/// 每页最多 100 条；`is_truncated = true` 时用 [`next_continuation_token`](Self::next_continuation_token)
/// 继续请求。
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListInventoryConfigurationResult")]
pub struct ListInventoryConfigurationResult {
    /// 本页清单任务
    #[serde(rename = "InventoryConfiguration", default)]
    pub configurations: Vec<InventoryConfiguration>,

    /// 是否还有下一页
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 当前页标记（对应请求中的 continuation-token）
    #[serde(rename = "ContinuationToken", default)]
    pub continuation_token: Option<String>,

    /// 下一页标记
    #[serde(rename = "NextContinuationToken", default)]
    pub next_continuation_token: Option<String>,
}

/// POST Bucket inventory 响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/83382>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "PostInventoryResult")]
pub struct PostInventoryResult {
    /// 一次性清单任务 JobId
    #[serde(rename = "JobId", default)]
    pub job_id: String,
}
