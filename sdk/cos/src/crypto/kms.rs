//! 腾讯云 KMS 主密钥（基于 [`tencent_cloud_kms`]）

use std::sync::Arc;

use secrecy::ExposeSecret;
use tencent_cloud_common::{Credential, Region};
use tencent_cloud_kms::{Client as KmsClient, DecryptRequest, EncryptRequest};

use super::cipher_data::WRAP_ALG_KMS;
use crate::{CosError, CosResult};

const DEFAULT_ENDPOINT: &str = "kms.tencentcloudapi.com";

/// KMS 主密钥包装器（`wrap_algorithm = KMS/TencentCloud`）
#[derive(Clone)]
pub struct KmsMasterCipher {
    client: Arc<KmsClient>,
    key_id: String,
    mat_desc: String,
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
        let region = Region::from(region.as_ref());
        let client = KmsClient::new_with_endpoint(credential, region, endpoint.into())
            .map_err(|e| CosError::InvalidConfig(format!("kms client: {e}")))?;
        Ok(Self {
            client: Arc::new(client),
            key_id,
            mat_desc: mat_desc.into(),
        })
    }
}

impl KmsMasterCipher {
    pub(crate) fn wrap_algorithm(&self) -> &str {
        WRAP_ALG_KMS
    }

    pub(crate) fn mat_desc(&self) -> &str {
        &self.mat_desc
    }

    pub(crate) async fn encrypt(&self, plaintext: &[u8]) -> CosResult<Vec<u8>> {
        let mut request = EncryptRequest::from_plaintext_bytes(&self.key_id, plaintext);
        if !self.mat_desc.is_empty() {
            request.encryption_context = Some(self.mat_desc.clone());
        }
        let resp = self
            .client
            .encrypt(request)
            .await
            .map_err(|e| CosError::Internal(format!("kms Encrypt: {e}")))?;
        Ok(resp
            .into_inner()
            .ciphertext_blob
            .expose_secret()
            .as_bytes()
            .to_vec())
    }

    pub(crate) async fn decrypt(&self, ciphertext: &[u8]) -> CosResult<Vec<u8>> {
        let blob = std::str::from_utf8(ciphertext)
            .map_err(|e| CosError::InvalidParameter(format!("kms ciphertext not utf8: {e}")))?;
        let mut request = DecryptRequest::builder().ciphertext_blob(blob).build();
        if !self.mat_desc.is_empty() {
            request.encryption_context = Some(self.mat_desc.clone());
        }
        let resp = self
            .client
            .decrypt(request)
            .await
            .map_err(|e| CosError::Internal(format!("kms Decrypt: {e}")))?;
        resp.plaintext_bytes()
            .map_err(|e| CosError::Internal(format!("kms Decrypt plaintext: {e}")))
    }
}
