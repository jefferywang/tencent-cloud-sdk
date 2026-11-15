use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 最多 100 条 [`CorsRule`]；配置 XML 不超过 64KB。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "CORSConfiguration")]
pub struct CorsConfiguration {
    /// CORS 规则列表
    #[serde(rename = "CORSRule", default)]
    pub rules: Vec<CorsRule>,

    /// 是否返回 `Vary: Origin` 头部，默认 `false`
    #[serde(
        rename = "ResponseVary",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub response_vary: Option<bool>,
}

/// 单条 CORS 规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct CorsRule {
    /// 规则 ID（可选，便于 GET 时定位）
    #[builder(into)]
    #[serde(rename = "ID", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 允许的来源，可配置多个；支持 `*`（不推荐）
    #[serde(rename = "AllowedOrigin", default)]
    pub allowed_origins: Vec<String>,

    /// 允许的方法：`PUT` / `GET` / `POST` / `DELETE` / `HEAD`
    #[serde(rename = "AllowedMethod", default)]
    pub allowed_methods: Vec<String>,

    /// 允许的自定义请求头，可配置 `*`
    #[serde(
        rename = "AllowedHeader",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub allowed_headers: Vec<String>,

    /// 暴露给浏览器的响应头（不可为 `*`）
    #[serde(
        rename = "ExposeHeader",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub expose_headers: Vec<String>,

    /// 预检结果缓存秒数
    #[serde(
        rename = "MaxAgeSeconds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_age_seconds: Option<i64>,
}
