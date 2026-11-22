//! Rapid Bucket CreateSession 类型
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/139738>

use bon::Builder;
use serde::{Deserialize, Serialize};
use tencent_cloud_common::Credential;

use crate::{CosOptions, FromHttpResponse};

/// CreateSession 请求选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct CreateSessionOptions {
    /// 会话模式：`ReadOnly` / `ReadWrite`；不传时由服务端先申 ReadWrite 再回退 ReadOnly
    #[builder(into)]
    #[cos(header = "x-cos-create-session-mode")]
    pub mode: Option<String>,
}

/// CreateSession 响应
#[derive(Debug, Clone, Default, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "CreateSessionResult")]
pub struct CreateSessionResult {
    /// 临时凭证
    #[serde(rename = "Credentials", default)]
    pub credentials: CreateSessionCredentials,
}

/// 会话临时凭证三元组
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateSessionCredentials {
    /// 临时 SecretId（AccessKeyId）
    #[serde(rename = "AccessKeyId", default)]
    pub access_key_id: String,

    /// 临时 SecretKey（SecretAccessKey）
    #[serde(rename = "SecretAccessKey", default)]
    pub secret_access_key: String,

    /// 临时 Token；后续请求需通过 `x-cos-security-token` 携带
    #[serde(rename = "SessionToken", default)]
    pub session_token: String,

    /// 过期时间（ISO 8601 UTC）
    #[serde(rename = "Expiration", default)]
    pub expiration: String,
}

impl CreateSessionCredentials {
    /// 转为可用于签名的 [`Credential`]（含 SessionToken）
    pub fn to_credential(&self) -> Credential {
        Credential::builder()
            .secret_id(self.access_key_id.clone())
            .secret_key(self.secret_access_key.clone())
            .token(self.session_token.clone())
            .build()
    }
}
