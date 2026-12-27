//! 跨接口分组共享的数据类型。
//!
//! 官方文档：<https://cloud.tencent.com/document/product/266/31773>

use bon::Builder;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

pub(crate) fn expose_option_secret(secret: &Option<SecretString>) -> Option<&str> {
    secret.as_ref().map(ExposeSecret::expose_secret)
}

/// 临时凭证。
///
/// 被如下接口引用：ApplyUpload。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TempCertificate {
    /// 临时安全证书 Id。敏感字段，受 [`SecretString`] 保护。示例值：`AKID**`
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub secret_id: Option<SecretString>,
    /// 临时安全证书 Key。敏感字段，受 [`SecretString`] 保护。示例值：`IUJH**`
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub secret_key: Option<SecretString>,
    /// Token 值。敏感字段，受 [`SecretString`] 保护。示例值：`HdWx**`
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub token: Option<SecretString>,
    /// 证书无效的时间，返回 Unix 时间戳，精确到秒。示例值：`1742478734`
    pub expired_time: Option<u64>,
}

impl std::fmt::Debug for TempCertificate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TempCertificate")
            .field("secret_id", &self.secret_id.as_ref().map(|_| "***"))
            .field("secret_key", &self.secret_key.as_ref().map(|_| "***"))
            .field("token", &self.token.as_ref().map(|_| "***"))
            .field("expired_time", &self.expired_time)
            .finish()
    }
}

impl TempCertificate {
    /// 暴露临时安全证书 Id 明文。
    pub fn secret_id(&self) -> Option<&str> {
        expose_option_secret(&self.secret_id)
    }

    /// 暴露临时安全证书 Key 明文。
    pub fn secret_key(&self) -> Option<&str> {
        expose_option_secret(&self.secret_key)
    }

    /// 暴露 Token 明文。
    pub fn token(&self) -> Option<&str> {
        expose_option_secret(&self.token)
    }
}

/// 时间范围。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TimeRange {
    /// 开始时间，使用 ISO 日期格式。
    #[builder(into)]
    pub after: Option<String>,
    /// 结束时间，使用 ISO 日期格式。
    #[builder(into)]
    pub before: Option<String>,
}

/// 排序方式。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SortBy {
    /// 排序字段。
    #[builder(into)]
    pub field: Option<String>,
    /// 排序方式，可选值：`Asc`（升序）、`Desc`（降序）。
    #[builder(into)]
    pub order: Option<String>,
}
