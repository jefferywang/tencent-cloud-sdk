//! 腾讯云 KMS 主密钥

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tencent_cloud_common::{
    BaseResponse, ClientProfile, Credential, HttpProfile, Region, SdkClient, SdkRequest,
};

use super::cipher_data::WRAP_ALG_KMS;
use crate::{CosError, CosResult};

const KMS_SERVICE: &str = "kms";
const KMS_VERSION: &str = "2019-01-18";
const DEFAULT_ENDPOINT: &str = "kms.tencentcloudapi.com";

/// KMS 主密钥包装器（`wrap_algorithm = KMS/TencentCloud`）
#[derive(Clone)]
pub struct KmsMasterCipher {
    client: Arc<SdkClient>,
    key_id: String,
    mat_desc: String,
    region: Region,
}

impl KmsMasterCipher {
    /// 使用凭证与 CMK ID 创建
    ///
    /// `region` 如 `ap-guangzhou`（亦接受 [`crate::Region`] 的 `Display` 值）。
    /// `mat_desc` 为 JSON 字符串（可空）；非空时作为 KMS `EncryptionContext`，
    /// 解密时必须完全一致。
    pub fn new(
        credential: Credential,
        region: impl AsRef<str>,
        key_id: impl Into<String>,
        mat_desc: impl Into<String>,
    ) -> CosResult<Self> {
        Self::with_endpoint(credential, region, key_id, mat_desc, DEFAULT_ENDPOINT)
    }

    /// 自定义 KMS endpoint（如内网 `kms.internal.tencentcloudapi.com`）
    pub fn with_endpoint(
        credential: Credential,
        region: impl AsRef<str>,
        key_id: impl Into<String>,
        mat_desc: impl Into<String>,
        endpoint: impl Into<String>,
    ) -> CosResult<Self> {
        let key_id = key_id.into();
        if key_id.is_empty() {
            return Err(CosError::InvalidParameter(
                "KMS key_id must not be empty".into(),
            ));
        }
        let region = Region::try_from(region.as_ref())
            .map_err(|e| CosError::InvalidParameter(format!("invalid kms region: {e}")))?;
        let client = SdkClient::builder()
            .credential(credential)
            .region(region.clone())
            .client_name("tencent-cloud-cos-crypto")
            .endpoint(endpoint.into())
            .http_profile(HttpProfile::default())
            .client_profile(ClientProfile::default())
            .build()
            .map_err(|e| CosError::InvalidConfig(format!("kms client: {e}")))?;
        Ok(Self {
            client: Arc::new(client),
            key_id,
            mat_desc: mat_desc.into(),
            region,
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct EncryptPayload {
    key_id: String,
    plaintext: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    encryption_context: String,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct DecryptPayload {
    ciphertext_blob: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    encryption_context: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct EncryptResult {
    ciphertext_blob: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct DecryptResult {
    plaintext: Option<String>,
}

impl KmsMasterCipher {
    pub(crate) fn wrap_algorithm(&self) -> &str {
        WRAP_ALG_KMS
    }

    pub(crate) fn mat_desc(&self) -> &str {
        &self.mat_desc
    }

    pub(crate) async fn encrypt(&self, plaintext: &[u8]) -> CosResult<Vec<u8>> {
        use base64::{Engine, engine::general_purpose::STANDARD as B64};
        let payload = EncryptPayload {
            key_id: self.key_id.clone(),
            plaintext: B64.encode(plaintext),
            encryption_context: self.mat_desc.clone(),
        };
        let req = SdkRequest::builder()
            .action("Encrypt")
            .service(KMS_SERVICE)
            .version(KMS_VERSION)
            .region(self.region.clone())
            .payload(payload)
            .build();
        let base: BaseResponse<EncryptResult> = self
            .client
            .execute_raw(req)
            .await
            .map_err(|e| CosError::Internal(format!("kms Encrypt: {e}")))?;
        let data: EncryptResult = tencent_cloud_common::SdkResult::<EncryptResult>::from(base)
            .map_err(|e| CosError::Internal(format!("kms Encrypt: {e}")))?;
        let blob = data.ciphertext_blob.ok_or_else(|| {
            CosError::Internal("kms Encrypt response missing CiphertextBlob".into())
        })?;
        Ok(blob.into_bytes())
    }

    pub(crate) async fn decrypt(&self, ciphertext: &[u8]) -> CosResult<Vec<u8>> {
        use base64::{Engine, engine::general_purpose::STANDARD as B64};
        let blob = std::str::from_utf8(ciphertext)
            .map_err(|e| CosError::InvalidParameter(format!("kms ciphertext not utf8: {e}")))?;
        let payload = DecryptPayload {
            ciphertext_blob: blob.to_string(),
            encryption_context: self.mat_desc.clone(),
        };
        let req = SdkRequest::builder()
            .action("Decrypt")
            .service(KMS_SERVICE)
            .version(KMS_VERSION)
            .region(self.region.clone())
            .payload(payload)
            .build();
        let base: BaseResponse<DecryptResult> = self
            .client
            .execute_raw(req)
            .await
            .map_err(|e| CosError::Internal(format!("kms Decrypt: {e}")))?;
        let data: DecryptResult = tencent_cloud_common::SdkResult::<DecryptResult>::from(base)
            .map_err(|e| CosError::Internal(format!("kms Decrypt: {e}")))?;
        let plain_b64 = data
            .plaintext
            .ok_or_else(|| CosError::Internal("kms Decrypt response missing Plaintext".into()))?;
        B64.decode(plain_b64.as_bytes())
            .map_err(|e| CosError::Internal(format!("kms Decrypt plaintext base64: {e}")))
    }
}
