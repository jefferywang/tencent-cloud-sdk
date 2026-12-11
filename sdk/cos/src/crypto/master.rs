//! 主密钥抽象：包装 / 解包内容加密密钥（CEK）与 IV
//!
//! SDK 内置 [`AesMasterCipher`]（本地 AES-256-ECB）与 [`KmsMasterCipher`]（腾讯云 KMS），
//! 调用方也可为自定义 HSM / Vault / RSA 密钥实现 [`MasterCipher`] trait。

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use super::aes_master::AesMasterCipher;
#[cfg(feature = "crypto-kms")]
use super::kms::KmsMasterCipher;
use crate::CosResult;

/// 异步 trait 方法使用的装箱 Future 别名
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// 主密钥密码器 trait：加密 / 解密内容密钥（CEK）与 IV
///
/// 实现该 trait 即可接入任意主密钥托管服务（本地 AES、腾讯云 KMS、自建 HSM/Vault 等）。
pub trait MasterCipher: Send + Sync {
    /// 包装算法标识（写入 `x-cos-meta-client-side-encryption-wrap-alg`）
    fn wrap_algorithm(&self) -> &str;

    /// 材料描述 JSON 字符串（写入 `x-cos-meta-client-side-encryption-matdesc`）
    fn mat_desc(&self) -> &str;

    /// 加密明文（CEK 或 IV）
    fn encrypt<'a>(&'a self, plaintext: &'a [u8]) -> BoxFuture<'a, CosResult<Vec<u8>>>;

    /// 解密密文
    fn decrypt<'a>(&'a self, ciphertext: &'a [u8]) -> BoxFuture<'a, CosResult<Vec<u8>>>;
}

impl MasterCipher for AesMasterCipher {
    fn wrap_algorithm(&self) -> &str {
        AesMasterCipher::wrap_algorithm(self)
    }

    fn mat_desc(&self) -> &str {
        AesMasterCipher::mat_desc(self)
    }

    fn encrypt<'a>(&'a self, plaintext: &'a [u8]) -> BoxFuture<'a, CosResult<Vec<u8>>> {
        Box::pin(AesMasterCipher::encrypt(self, plaintext))
    }

    fn decrypt<'a>(&'a self, ciphertext: &'a [u8]) -> BoxFuture<'a, CosResult<Vec<u8>>> {
        Box::pin(AesMasterCipher::decrypt(self, ciphertext))
    }
}

#[cfg(feature = "crypto-kms")]
impl MasterCipher for KmsMasterCipher {
    fn wrap_algorithm(&self) -> &str {
        KmsMasterCipher::wrap_algorithm(self)
    }

    fn mat_desc(&self) -> &str {
        KmsMasterCipher::mat_desc(self)
    }

    fn encrypt<'a>(&'a self, plaintext: &'a [u8]) -> BoxFuture<'a, CosResult<Vec<u8>>> {
        Box::pin(KmsMasterCipher::encrypt(self, plaintext))
    }

    fn decrypt<'a>(&'a self, ciphertext: &'a [u8]) -> BoxFuture<'a, CosResult<Vec<u8>>> {
        Box::pin(KmsMasterCipher::decrypt(self, ciphertext))
    }
}

impl<T: MasterCipher + ?Sized> MasterCipher for Arc<T> {
    fn wrap_algorithm(&self) -> &str {
        (**self).wrap_algorithm()
    }

    fn mat_desc(&self) -> &str {
        (**self).mat_desc()
    }

    fn encrypt<'a>(&'a self, plaintext: &'a [u8]) -> BoxFuture<'a, CosResult<Vec<u8>>> {
        (**self).encrypt(plaintext)
    }

    fn decrypt<'a>(&'a self, ciphertext: &'a [u8]) -> BoxFuture<'a, CosResult<Vec<u8>>> {
        (**self).decrypt(ciphertext)
    }
}
