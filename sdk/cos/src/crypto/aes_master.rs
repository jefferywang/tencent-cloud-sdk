//! 本地 AES-256-ECB 主密钥（便于单测）

use aes::Aes256;
use aes::cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use secrecy::{ExposeSecret, SecretBox};

use super::cipher_data::WRAP_ALG_AES_ECB;
use crate::{CosError, CosResult};

/// 本地 AES-256-ECB 主密钥包装器
///
/// 仅包装 16 字节对齐的 CEK（32B）/ IV（16B）。
/// 与 `KMS/TencentCloud` 包装的加密对象**不互操作**。
pub struct AesMasterCipher {
    key: SecretBox<[u8; 32]>,
    mat_desc: String,
}

impl Clone for AesMasterCipher {
    fn clone(&self) -> Self {
        Self {
            key: SecretBox::new(Box::new(*self.key.expose_secret())),
            mat_desc: self.mat_desc.clone(),
        }
    }
}

impl AesMasterCipher {
    /// 使用 32 字节原始主密钥
    pub fn new(key: [u8; 32]) -> Self {
        Self {
            key: SecretBox::new(Box::new(key)),
            mat_desc: String::new(),
        }
    }

    /// 使用 Base64 编码的 32 字节主密钥
    pub fn from_base64(key_b64: &str) -> CosResult<Self> {
        use base64::{Engine, engine::general_purpose::STANDARD as B64};
        let raw = B64.decode(key_b64.trim()).map_err(|e| {
            CosError::InvalidParameter(format!("invalid aes master key base64: {e}"))
        })?;
        if raw.len() != 32 {
            return Err(CosError::InvalidParameter(format!(
                "aes master key must decode to 32 bytes, got {}",
                raw.len()
            )));
        }
        let mut key = [0u8; 32];
        key.copy_from_slice(&raw);
        Ok(Self::new(key))
    }

    /// 设置材料描述（JSON 字符串；解密时须完全一致）
    pub fn with_mat_desc(mut self, desc: impl Into<String>) -> Self {
        self.mat_desc = desc.into();
        self
    }

    pub(crate) fn wrap_algorithm(&self) -> &str {
        WRAP_ALG_AES_ECB
    }

    pub(crate) fn mat_desc(&self) -> &str {
        &self.mat_desc
    }

    pub(crate) async fn encrypt(&self, plaintext: &[u8]) -> CosResult<Vec<u8>> {
        self.encrypt_sync(plaintext)
    }

    pub(crate) async fn decrypt(&self, ciphertext: &[u8]) -> CosResult<Vec<u8>> {
        self.decrypt_sync(ciphertext)
    }

    fn cipher(&self) -> Aes256 {
        Aes256::new(self.key.expose_secret().into())
    }

    pub(crate) fn encrypt_sync(&self, plaintext: &[u8]) -> CosResult<Vec<u8>> {
        if !plaintext.len().is_multiple_of(16) {
            return Err(CosError::InvalidParameter(
                "AES/ECB plaintext length must be multiple of 16".into(),
            ));
        }
        let cipher = self.cipher();
        let mut out = plaintext.to_vec();
        for chunk in out.as_chunks_mut::<16>().0 {
            cipher.encrypt_block(chunk.into());
        }
        Ok(out)
    }

    fn decrypt_sync(&self, ciphertext: &[u8]) -> CosResult<Vec<u8>> {
        if !ciphertext.len().is_multiple_of(16) {
            return Err(CosError::InvalidParameter(
                "AES/ECB ciphertext length must be multiple of 16".into(),
            ));
        }
        let cipher = self.cipher();
        let mut out = ciphertext.to_vec();
        for chunk in out.as_chunks_mut::<16>().0 {
            cipher.decrypt_block(chunk.into());
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn wrap_roundtrip() {
        let master = AesMasterCipher::new([9u8; 32]);
        let cek = [1u8; 32];
        let enc = master.encrypt(&cek).await.unwrap();
        assert_ne!(enc, cek);
        let dec = master.decrypt(&enc).await.unwrap();
        assert_eq!(dec, cek);
    }

    /// AES-256-ECB 包装固定向量（与 `crypto/aes` 逐块 Encrypt 一致）
    #[test]
    fn matches_std_ecb_wrap_vector() {
        let master = AesMasterCipher::new([0x5a; 32]);
        let key: Vec<u8> = (1u8..=32).collect();
        let mut iv = [0u8; 16];
        for (i, b) in iv.iter_mut().take(8).enumerate() {
            *b = 0xa0 + i as u8;
        }
        iv[8..].copy_from_slice(&0x0000_0000_0001_2345u64.to_be_bytes());
        let wrapped_key = master.encrypt_sync(&key).unwrap();
        let wrapped_iv = master.encrypt_sync(&iv).unwrap();
        assert_eq!(
            hex::encode(&wrapped_key),
            "015f90371e27969ee691db5c06d58a0a99e870d299ef7eb23a70a767ef220e29"
        );
        assert_eq!(hex::encode(&wrapped_iv), "924ab266cd750077d9c4f629dfc7bc5c");
    }
}
