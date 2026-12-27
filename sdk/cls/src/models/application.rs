//! 网络应用、Agent 可观测与 OpenClaw 相关接口的请求、响应与数据类型。

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::common::{Filter, Tag};

/// `CreateNetworkApplication` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129006>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateNetworkApplicationRequest {
    /// 网络应用名称，长度不超过 64 字符，不能重复。
    ///
    /// 只能包含英文字母、数字、下划线、连字符、汉字，不能包含空格和其他特殊字符。
    #[builder(into)]
    pub name: String,
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[builder(into)]
    pub logset_id: String,
    /// 主题名称。不能为空字符串，不能包含字符 `|`。
    ///
    /// 不能使用 `cls_service_log`、`loglistener_status`、`loglistener_alarm`、`loglistener_business`、
    /// `cls_service_metric`。
    #[builder(into)]
    pub topic_name: String,
}

/// `CreateNetworkApplication` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129006>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateNetworkApplicationResponse {
    /// 网络应用 ID。
    pub network_app_id: Option<String>,
}

/// `DeleteNetworkApplication` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129005>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteNetworkApplicationRequest {
    /// 网络应用 ID。
    #[builder(into)]
    pub network_app_id: String,
}

/// `ModifyNetworkApplication` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129002>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyNetworkApplicationRequest {
    /// 网络应用 ID。
    #[builder(into)]
    pub network_app_id: String,
    /// 网络应用名称，长度不超过 64 字符，不能重复。
    ///
    /// 只能包含英文字母、数字、下划线、连字符、汉字，不能包含空格和其他特殊字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub name: Option<String>,
}

/// `DescribeNetworkApplications` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129003>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeNetworkApplicationsRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `name`：按照任务名称模糊过滤
    /// - `networkAppId`：按照网络应用 ID 过滤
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

/// `DescribeNetworkApplications` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129003>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeNetworkApplicationsResponse {
    /// 符合查询条件的网络应用列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<NetworkApplicationInfo>,
    /// 符合查询条件的总数。
    pub total: Option<u64>,
}

/// `DescribeNetworkApplicationDetail` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129004>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeNetworkApplicationDetailRequest {
    /// 网络应用 ID。
    #[builder(into)]
    pub network_app_id: String,
}

/// `DescribeNetworkApplicationDetail` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129004>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeNetworkApplicationDetailResponse {
    /// 指定的网络应用详情。
    pub info: Option<NetworkApplicationDetail>,
}

/// `CreateAgentApplication` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134210>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateAgentApplicationRequest {
    /// 应用名称。不能为空字符串，不能包含字符 `|`，不能超过 64 字符。
    #[builder(into)]
    pub application_name: String,
    /// 接入类型。
    ///
    /// - `Langfuse`：开源的 LLM 工程与可观测性平台
    /// - `Agent`：系统按统一规范自动创建对应的 CLS 主题，并打上统一标签
    #[builder(into)]
    pub access_type: String,
    /// 日志集 ID。通过 `DescribeLogsets` 获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub logset_id: Option<String>,
    /// 标签描述列表，可同时绑定标签到应用创建的主题和日志集。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tag>>,
}

/// `CreateAgentApplication` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134210>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateAgentApplicationResponse {
    /// 应用 ID。
    pub application_id: Option<String>,
    /// 日志主题列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub log_topics: Vec<AgentTopicInfo>,
    /// 指标主题列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub metrics_topics: Vec<AgentTopicInfo>,
}

/// `DeleteAgentApplication` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134209>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteAgentApplicationRequest {
    /// 应用 ID。
    #[builder(into)]
    pub application_id: String,
    /// 是否删除 Agent 应用关联的主题，默认 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub delete_topics: Option<bool>,
}

/// `ModifyAgentApplication` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134207>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyAgentApplicationRequest {
    /// 应用 ID。
    #[builder(into)]
    pub application_id: String,
    /// 应用名称。不能为空字符串，不能包含字符 `|`，不能超过 64 字符。
    #[builder(into)]
    pub application_name: String,
}

/// `DescribeAgentApplications` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134208>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeAgentApplicationsRequest {
    /// 过滤条件。每次请求的 Filters 的上限为 10，Filter.Values 的上限为 10。
    ///
    /// - `applicationName`：按照应用名称模糊过滤
    /// - `applicationId`：按照应用 ID 过滤
    /// - `accessType`：按照接入类型过滤，支持 `Langfuse`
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

/// `DescribeAgentApplications` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/134208>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeAgentApplicationsResponse {
    /// 符合查询条件的 Agent 应用列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub infos: Vec<AgentApplicationInfo>,
    /// 符合查询条件的总数。
    pub total: Option<u64>,
}

/// `CreateApiKey` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/141907>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateApiKeyRequest {
    /// 应用 ID。
    #[builder(into)]
    pub application_id: String,
    /// API Key 名称，最长 128 字符。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub api_key_name: Option<String>,
}

/// `CreateApiKey` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/141907>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateApiKeyResponse {
    /// 创建的 API Key 值。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    pub api_key: Option<SecretString>,
}

impl CreateApiKeyResponse {
    /// 暴露 API Key 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn api_key(&self) -> Option<&str> {
        self.api_key.as_ref().map(|v| v.expose_secret())
    }
}

/// `DeleteApiKey` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/141906>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteApiKeyRequest {
    /// 应用 ID。
    #[builder(into)]
    pub application_id: String,
    /// API Key ID。
    #[builder(into)]
    pub api_key_id: String,
}

/// `ModifyApiKeyStatus` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/141903>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyApiKeyStatusRequest {
    /// 应用 ID。
    #[builder(into)]
    pub application_id: String,
    /// API Key ID。
    #[builder(into)]
    pub api_key_id: String,
    /// 目标状态。`0`：禁用；`1`：启用。
    pub status: u64,
}

/// `DescribeApiKey` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/141905>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeApiKeyRequest {
    /// 应用 ID。
    #[builder(into)]
    pub application_id: String,
    /// API Key ID。
    #[builder(into)]
    pub api_key_id: String,
}

/// `DescribeApiKey` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/141905>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeApiKeyResponse {
    /// API Key ID。
    pub api_key_id: Option<String>,
    /// 应用 ID。
    pub application_id: Option<String>,
    /// API Key 名称。
    pub api_key_name: Option<String>,
    /// 状态。`0`：禁用；`1`：启用。
    pub status: Option<u64>,
    /// API Key 值。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    pub api_key: Option<SecretString>,
    /// 创建者子账号 Uin。
    pub sub_uin: Option<u64>,
    /// 地域。
    pub region: Option<String>,
    /// 最近使用时间，Unix 时间戳。
    pub last_used_time: Option<i64>,
    /// 创建时间，Unix 时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，Unix 时间戳。
    pub update_time: Option<i64>,
}

impl DescribeApiKeyResponse {
    /// 暴露 API Key 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn api_key(&self) -> Option<&str> {
        self.api_key.as_ref().map(|v| v.expose_secret())
    }
}

/// `DescribeApiKeys` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/141904>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeApiKeysRequest {
    /// 应用 ID。
    #[builder(into)]
    pub application_id: String,
    /// 分页偏移量，默认 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 分页大小，默认 `20`，最大 `100`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
}

/// `DescribeApiKeys` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/141904>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeApiKeysResponse {
    /// API Key 列表，其中 API Key 为掩码。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub api_keys: Vec<ApiKeyListItem>,
    /// API Key 总数。
    pub total_count: Option<u64>,
}

/// `OpenClawService` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129456>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OpenClawServiceRequest {
    /// 标签类型。`OpenClaw`：OpenClaw 类型；`ClawPro`：ClawPro 类型。
    #[builder(into)]
    pub tag: String,
    /// 是否创建 trace 主题，默认为 `false`。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub enable_trace: Option<bool>,
}

/// `OpenClawService` 返回数据
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/129456>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OpenClawServiceResponse {
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 日志集名称。
    pub logset_name: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志主题名称。
    pub topic_name: Option<String>,
    /// 指标主题 ID。
    pub metric_topic_id: Option<String>,
    /// 指标主题名称。
    pub metric_topic_name: Option<String>,
    /// 机器组 ID。
    pub machine_group_id: Option<String>,
    /// 机器组名称。
    pub machine_group_name: Option<String>,
    /// 应用日志采集配置 ID。
    pub app_log_config_id: Option<String>,
    /// 应用日志采集配置名称。
    pub app_log_config_name: Option<String>,
    /// 会话日志采集配置 ID。
    pub session_log_config_id: Option<String>,
    /// 会话日志采集配置名称。
    pub session_log_config_name: Option<String>,
    /// trace 主题 ID。
    pub trace_topic_id: Option<String>,
    /// trace 主题名称。
    pub trace_topic_name: Option<String>,
}

/// 网络应用信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NetworkApplicationInfo {
    /// 网络应用 ID。
    pub network_app_id: Option<String>,
    /// 网络应用名称。
    pub name: Option<String>,
    /// 地域，如 `ap-chengdu`。
    pub region: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 主账号 ID。
    pub uin: Option<u64>,
    /// 子账号 ID。
    pub sub_uin: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
}

/// 网络应用详情
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct NetworkApplicationDetail {
    /// 网络应用 ID。
    pub network_app_id: Option<String>,
    /// 网络应用名称。
    pub name: Option<String>,
    /// 地域，如 `ap-chengdu`。
    pub region: Option<String>,
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 应用 token。敏感字段，受 [`SecretString`] 保护。
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    pub token: Option<SecretString>,
    /// 主账号 ID。
    pub uin: Option<u64>,
    /// 子账号 ID。
    pub sub_uin: Option<u64>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
}

impl NetworkApplicationDetail {
    /// 暴露应用 token 明文。
    ///
    /// **注意**：调用后不要将返回值长期保存或克隆到非 zeroize 容器中。
    pub fn token(&self) -> Option<&str> {
        self.token.as_ref().map(|v| v.expose_secret())
    }
}

/// Agent 应用主题信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AgentTopicInfo {
    /// 日志主题 ID。
    pub topic_id: Option<String>,
    /// 主题对应的标识。Langfuse 类型对应一个 `trace` 标识的日志主题。
    pub flag: Option<String>,
}

/// Agent 应用信息
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AgentApplicationInfo {
    /// 应用 ID。
    pub application_id: Option<String>,
    /// 应用名称。
    pub application_name: Option<String>,
    /// 接入类型，如 `Langfuse`。
    pub access_type: Option<String>,
    /// 应用下资源所属地域，如 `ap-guangzhou`。
    pub region: Option<String>,
    /// 日志主题列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub log_topics: Vec<AgentTopicInfo>,
    /// 指标主题列表。
    #[serde(deserialize_with = "tencent_cloud_common::null_to_default")]
    pub metrics_topics: Vec<AgentTopicInfo>,
    /// 创建时间，秒级时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，秒级时间戳。
    pub update_time: Option<i64>,
    /// 日志集 ID。
    pub logset_id: Option<String>,
    /// 服务方名称。
    pub assumer_name: Option<String>,
    /// 服务方子名称。
    pub sub_assumer_name: Option<String>,
    /// 服务方 Uin。
    pub assumer_uin: Option<u64>,
    /// 服务方使用的角色。
    pub role_name: Option<String>,
}

/// API Key 列表项
///
/// 官方文档：<https://cloud.tencent.com/document/product/614/56471>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApiKeyListItem {
    /// API Key ID。
    pub api_key_id: Option<String>,
    /// 应用 ID。
    pub application_id: Option<String>,
    /// API Key 名称。
    pub api_key_name: Option<String>,
    /// 状态。`0`：禁用；`1`：启用。
    pub status: Option<u64>,
    /// API Key 掩码，不是明文。
    pub api_key: Option<String>,
    /// 创建者子账号 Uin。
    pub sub_uin: Option<u64>,
    /// 地域。
    pub region: Option<String>,
    /// 最近使用时间，Unix 时间戳。
    pub last_used_time: Option<i64>,
    /// 创建时间，Unix 时间戳。
    pub create_time: Option<i64>,
    /// 更新时间，Unix 时间戳。
    pub update_time: Option<i64>,
}
