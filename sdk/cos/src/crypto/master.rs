//! 主密钥：包装 / 解包内容加密密钥（CEK）与 IV

use super::aes_master::AesMasterCipher;
use super::kms::KmsMasterCipher;
use crate::CosResult;

/// 主密钥密码器：加密 CEK/IV 后写入对象元数据
///
/// - [`Aes`](Self::Aes)：本地 AES-256-ECB（便于测试）
/// - [`Kms`](Self::Kms)：腾讯云 KMS
#[derive(Clone)]
pub enum MasterCipher {
    /// 本地 AES 主密钥
    Aes(AesMasterCipher),
    /// 腾讯云 KMS 主密钥
    Kms(KmsMasterCipher),
}

impl MasterCipher {
    /// 从 AES 主密钥构造
    pub fn from_aes(cipher: AesMasterCipher) -> Self {
        Self::Aes(cipher)
    }

    /// 从 KMS 主密钥构造
    pub fn from_kms(cipher: KmsMasterCipher) -> Self {
        Self::Kms(cipher)
    }

    /// 包装算法标识
    pub fn wrap_algorithm(&self) -> &str {
        match self {
            Self::Aes(c) => c.wrap_algorithm(),
            Self::Kms(c) => c.wrap_algorithm(),
        }
    }

    /// 材料描述 JSON 字符串
    pub fn mat_desc(&self) -> &str {
        match self {
            Self::Aes(c) => c.mat_desc(),
            Self::Kms(c) => c.mat_desc(),
        }
    }

    /// 加密明文（CEK 或 IV）
    pub async fn encrypt(&self, plaintext: &[u8]) -> CosResult<Vec<u8>> {
        match self {
            Self::Aes(c) => c.encrypt(plaintext).await,
            Self::Kms(c) => c.encrypt(plaintext).await,
        }
    }

    /// 解密密文
    pub async fn decrypt(&self, ciphertext: &[u8]) -> CosResult<Vec<u8>> {
        match self {
            Self::Aes(c) => c.decrypt(ciphertext).await,
            Self::Kms(c) => c.decrypt(ciphertext).await,
        }
    }
}
