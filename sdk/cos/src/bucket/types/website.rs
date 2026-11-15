use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 配置 XML 不超过 64KB；PUT 为覆盖写。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "WebsiteConfiguration")]
pub struct WebsiteConfiguration {
    /// 索引文档（必选）
    #[serde(rename = "IndexDocument")]
    pub index_document: WebsiteIndexDocument,

    /// 将所有请求重定向到指定协议（仅支持 `https`）
    #[serde(
        rename = "RedirectAllRequestsTo",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub redirect_all_requests_to: Option<WebsiteRedirectAllRequestsTo>,

    /// 是否忽略 HTML 扩展名：`Enabled` / `Disabled`，默认 `Disabled`
    #[serde(
        rename = "AutoAddressing",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_addressing: Option<WebsiteAutoAddressing>,

    /// 错误文档
    #[serde(
        rename = "ErrorDocument",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub error_document: Option<WebsiteErrorDocument>,

    /// 重定向规则（最多 100 条）
    #[serde(
        rename = "RoutingRules",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub routing_rules: Option<WebsiteRoutingRules>,
}

/// 索引文档
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteIndexDocument {
    /// 索引文档后缀，如 `index.html`
    #[builder(into)]
    #[serde(rename = "Suffix")]
    pub suffix: String,
}

/// 全站重定向
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRedirectAllRequestsTo {
    /// 目标协议，只能为 `https`
    #[builder(into)]
    #[serde(rename = "Protocol", default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
}

/// 是否忽略 HTML 扩展名
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteAutoAddressing {
    /// `Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// 错误文档
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteErrorDocument {
    /// 通用错误文档对象键
    #[builder(into)]
    #[serde(rename = "Key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// 命中错误文档时是否保留原 HTTP 状态码：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(
        rename = "OriginalHttpStatus",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_http_status: Option<String>,

    /// 404 是否展示公益页面：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(
        rename = "Charity404",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub charity_404: Option<String>,
}

/// 重定向规则列表
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRoutingRules {
    /// 单条规则（最多 100）
    #[builder(default)]
    #[serde(rename = "RoutingRule", default)]
    pub rules: Vec<WebsiteRoutingRule>,
}

/// 单条网站重定向规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRoutingRule {
    /// 匹配条件
    #[serde(rename = "Condition")]
    pub condition: WebsiteRoutingCondition,

    /// 重定向目标
    #[serde(rename = "Redirect")]
    pub redirect: WebsiteRoutingRedirect,
}

/// 重定向条件（`HttpErrorCodeReturnedEquals` 与 `KeyPrefixEquals` 必选其一）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRoutingCondition {
    /// 匹配的 4XX 错误码，如 403、404
    #[serde(
        rename = "HttpErrorCodeReturnedEquals",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 匹配的 HTTP 错误码
    pub http_error_code_returned_equals: Option<i32>,

    /// 对象键前缀匹配
    #[builder(into)]
    #[serde(
        rename = "KeyPrefixEquals",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 键前缀等于
    pub key_prefix_equals: Option<String>,
}

/// 重定向目标（`ReplaceKeyWith` 与 `ReplaceKeyPrefixWith` 必选其一）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRoutingRedirect {
    /// 目标协议，只能为 `https`
    #[builder(into)]
    #[serde(rename = "Protocol", default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,

    /// 替换整个对象键
    #[builder(into)]
    #[serde(
        rename = "ReplaceKeyWith",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 替换键为
    pub replace_key_with: Option<String>,

    /// 仅替换匹配到的前缀（需配合 `KeyPrefixEquals`）
    #[builder(into)]
    #[serde(
        rename = "ReplaceKeyPrefixWith",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 替换键前缀为
    pub replace_key_prefix_with: Option<String>,

    /// URL 是否跟随替换：`Enabled` / `Disabled`，默认 `Enabled`
    #[builder(into)]
    #[serde(
        rename = "URLRedirect",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub url_redirect: Option<String>,
}
