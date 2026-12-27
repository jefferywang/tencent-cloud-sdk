//! 云产品接入与服务开通相关接口的请求、响应与数据类型。

use bon::Builder;
use serde::{Deserialize, Serialize};

use super::common::{Filter, Tag};
use super::topic_types::{CustomKmsInfo, TopicExtendInfo};

/// `DescribeCloudProductLogTasks` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117419>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCloudProductLogTasksRequest {
    /// 分页的偏移量，默认值为 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页单页限制数目，默认值为 `20`，最大值 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 过滤条件。
    ///
    /// - `assumerName`：按照云产品标识过滤，如 `CDS`、`CDB`、`PostgreSQL`
    /// - `logType`：按照日志类型过滤，如 `CDB-AUDIT`、`MongoDB-SlowLog`
    /// - `instanceId`：按照实例 ID 过滤
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 是否携带主题和日志集的标签信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub with_tags: Option<bool>,
}

/// `DescribeCloudProductLogTasks` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117419>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCloudProductLogTasksResponse {
    /// 日志配置详情列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tasks: Vec<CloudProductLogTaskInfo>,
    /// 日志配置总数。
    pub total_count: Option<u64>,
    /// 额外信息，如查询主题、日志集标签信息错误。
    pub message: Option<String>,
}

/// `CreateCloudProductLogCollection` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117421>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCloudProductLogCollectionRequest {
    /// 实例 ID，通过各个接入云产品官方文档获取。
    #[builder(into)]
    pub instance_id: String,
    /// 云产品标识。
    ///
    /// 支持 `APIS`、`BH`、`CDB`、`CDS`、`CFS`、`CLB`、`CSIP`、`CWP`、`DCDB`、`DNSPod`、`EMR`、`HTTPDNS`、
    /// `KHL`、`llmsgw`、`MariaDB`、`MDP`、`MongoDB`、`PostgreSQL`、`TCSS`、`TDSQL-C`、`TDStore`、
    /// `TencentDB-Redis`、`TEO`、`TokenHub`、`TSE`。
    #[builder(into)]
    pub assumer_name: String,
    /// 日志类型，如 `CDB-AUDIT`、`MongoDB-SlowLog`，各云产品支持的日志类型见官方文档。
    #[builder(into)]
    pub log_type: String,
    /// 云产品地域。不同日志类型的入参格式存在差异，详见官方文档。
    ///
    /// - 短地域码，如 `gz`：CDB-AUDIT、TDSQL-C-AUDIT、MongoDB-AUDIT、PostgreSQL 等
    /// - 长地域码，如 `ap-guangzhou`：CDS、MongoDB-SlowLog、MongoDB-ErrorLog、CFS-AUDIT 等
    /// - BH 专用名：`overseas-polaris`、`fsi-polaris`、`general-polaris`、`intl-sg-prod`
    #[builder(into)]
    pub cloud_product_region: String,
    /// CLS 目标地域，如 `ap-guangzhou`。
    #[builder(into)]
    pub cls_region: String,
    /// 日志集名称，未填 `logset_id` 时必填。若日志集不存在，将自动创建。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_name: Option<String>,
    /// 日志主题名称，未填 `topic_id` 时必填。若日志主题不存在，将自动创建。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_name: Option<String>,
    /// 日志配置扩展信息，一般用于存储额外的日志投递配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extend: Option<String>,
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
    /// 日志主题 ID。通过 `DescribeTopics` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 标签描述列表，可同时绑定标签到相应的主题。
    ///
    /// 最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
    /// 日志主题信息。传递 `topic_name` 创建投递任务时，会创建具备这些属性的日志主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_config: Option<CloudProductTopicConfig>,
}

/// `CreateCloudProductLogCollection` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117421>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCloudProductLogCollectionResponse {
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志主题名称。
    pub topic_name: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 日志集名称。
    pub logset_name: Option<String>,
    /// 状态。`-1`：创建中；`1`：创建完成。
    pub status: Option<i64>,
}

/// `DeleteCloudProductLogCollection` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117420>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteCloudProductLogCollectionRequest {
    /// 实例 ID。
    #[builder(into)]
    pub instance_id: String,
    /// 云产品标识。
    ///
    /// 支持 `CDS`、`CWP`、`CDB`、`TDSQL-C`、`MongoDB`、`TDStore`、`DCDB`、`MariaDB`、`PostgreSQL`、`BH`、`APIS`。
    #[builder(into)]
    pub assumer_name: String,
    /// 日志类型，如 `CDB-AUDIT`、`MongoDB-SlowLog`，可选值见官方文档。
    #[builder(into)]
    pub log_type: String,
    /// 云产品地域，如 `gz` 或 `ap-guangzhou`。不同日志类型的入参格式存在差异，详见官方文档。
    #[builder(into)]
    pub cloud_product_region: String,
    /// 是否删除关联的主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_delete_topic: Option<bool>,
    /// 是否删除关联的日志集。如果日志集下还有主题，不会进行删除。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_delete_logset: Option<bool>,
}

/// `DeleteCloudProductLogCollection` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117420>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteCloudProductLogCollectionResponse {
    /// 状态。`0`：创建中；`1`：创建完成；`2`：删除中；`3`：删除完成。
    pub status: Option<i64>,
}

/// `ModifyCloudProductLogCollection` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117418>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCloudProductLogCollectionRequest {
    /// 实例 ID。
    #[builder(into)]
    pub instance_id: String,
    /// 云产品标识。
    ///
    /// 支持 `CDS`、`CWP`、`CDB`、`TDSQL-C`、`MongoDB`、`TDStore`、`DCDB`、`MariaDB`、`PostgreSQL`、`BH`、`APIS`。
    #[builder(into)]
    pub assumer_name: String,
    /// 日志类型，如 `CDB-AUDIT`、`MongoDB-SlowLog`，可选值见官方文档。
    #[builder(into)]
    pub log_type: String,
    /// 云产品地域，如 `gz` 或 `ap-guangzhou`。不同日志类型的入参格式存在差异，详见官方文档。
    #[builder(into)]
    pub cloud_product_region: String,
    /// 日志配置拓展信息，一般用于存储额外的日志投递配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extend: Option<String>,
    /// 标签描述列表，可同时绑定标签到相应的日志集和主题。
    ///
    /// 最大支持 10 个标签键值对，同一个资源只能绑定到同一个标签键下。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `ModifyCloudProductLogCollection` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/117418>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyCloudProductLogCollectionResponse {
    /// 额外信息，如修改主题、日志集标签失败。
    pub message: Option<String>,
}

/// `OpenClsService` 请求参数
///
/// 官方接口无业务入参。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/132611>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OpenClsServiceRequest {}

/// `GetClsService` 请求参数
///
/// 官方接口无业务入参。
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/132612>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetClsServiceRequest {}

/// `GetClsService` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/132612>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetClsServiceResponse {
    /// 账户服务开通状态。`0`：服务已开通；`1`：服务未开通。
    pub status: Option<u64>,
}

/// 云产品日志投递任务信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloudProductLogTaskInfo {
    /// 日志服务地域。
    pub cls_region: Option<String>,
    /// 实例 ID。
    pub instance_id: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志配置拓展信息，一般用于存储额外的日志投递配置。
    pub extend: Option<String>,
    /// 日志类型，如 `CDB-AUDIT`、`MongoDB-SlowLog`。
    pub log_type: Option<String>,
    /// 任务状态。`0`：创建中；`1`：创建完成；`2`：删除中。
    pub status: Option<i64>,
    /// 投递任务关联主题的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub topic_tags: Vec<Tag>,
    /// 投递任务关联日志集的标签信息。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub logset_tags: Vec<Tag>,
    /// 应用 ID。
    pub application_id: Option<String>,
}

/// 云产品投递任务主题配置信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloudProductTopicConfig {
    /// 加密相关参数。`0`：不加密（默认）；`1`：kms-cls 云产品密钥加密。
    ///
    /// 仅支持加密的地域并且开白用户可以传此参数，其他场景不能传递。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encryption: Option<u64>,
    /// 主题分区个数。默认创建 1 个，最大支持创建 10 个分区。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub partition_count: Option<u64>,
    /// 是否开启自动分裂，默认值为 `true`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub auto_split: Option<bool>,
    /// 开启自动分裂后，每个主题能够允许的最大分区数，默认值为 `50`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub max_split_partitions: Option<u64>,
    /// 日志主题的存储类型。`hot`：标准存储（默认）；`cold`：低频存储。指标主题不支持该配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub storage_type: Option<String>,
    /// 存储时间，单位：天，取值为 `3640` 时代表永久保存。
    ///
    /// 日志主题标准存储支持 1 ～ 3600 天，低频存储支持 7 ～ 3600 天；指标主题支持 1 ～ 3600 天。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub period: Option<u64>,
    /// 日志沉降配置。`0`：关闭日志沉降；非 `0`：开启日志沉降后标准存储的天数。
    ///
    /// 非 `0` 时需要大于等于 7 且小于 `period`。仅在 `storage_type` 为 `hot` 时生效，指标主题不支持该配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub hot_period: Option<u64>,
    /// 计费模式。`0`：按使用功能计费；`1`：按原始日志量计费（目前仅面向少部分客户支持）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub billing_mode: Option<u64>,
    /// 主题描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub describes: Option<String>,
    /// 是否开启记录公网来源 IP 和服务端接收时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_source_from: Option<bool>,
    /// 免鉴权开关，默认 `false`。开启后将支持指定操作匿名访问该日志主题。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub is_web_tracking: Option<bool>,
    /// 用户自定义 KMS 密钥信息，为空则使用默认密钥。`encryption` 为 `1` 时有效。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub custom_kms_info: Option<CustomKmsInfo>,
    /// 主题自定义 ID，格式为：用户自定义部分-用户 APPID，需保证全地域唯一。未填写时自动生成。
    ///
    /// 用户自定义部分仅支持小写字母、数字和 `-`，且不能以 `-` 开头和结尾，长度为 3 ～ 40 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub topic_id: Option<String>,
    /// 主题扩展信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub extends: Option<TopicExtendInfo>,
}
