use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// - GET：<https://cloud.tencent.com/document/product/436/40137>
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ServerSideEncryptionConfiguration")]
pub struct ServerSideEncryptionConfiguration {
    /// 加密规则（通常一条）
    #[builder(default)]
    #[serde(rename = "Rule", default)]
    pub rules: Vec<ServerSideEncryptionRule>,
}

/// 单条默认加密规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ServerSideEncryptionRule {
    /// 默认服务端加密配置
    #[serde(rename = "ApplyServerSideEncryptionByDefault")]
    pub apply_server_side_encryption_by_default: ApplyServerSideEncryptionByDefault,
}

/// 默认服务端加密参数
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ApplyServerSideEncryptionByDefault {
    /// `AES256` / `SM4` / `KMS`
    #[builder(into)]
    #[serde(rename = "SSEAlgorithm")]
    pub sse_algorithm: String,

    /// KMS 用户主密钥 CMK（`SSEAlgorithm = KMS` 时可选）
    #[builder(into)]
    #[serde(
        rename = "KMSMasterKeyID",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub kms_master_key_id: Option<String>,

    /// KMS 加密算法：`AES256` / `SM4`（仅 PUT，默认 AES256）
    #[builder(into)]
    #[serde(
        rename = "KMSAlgorithm",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub kms_algorithm: Option<String>,
}
