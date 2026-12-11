//! ContentCipher：生成 / 恢复 CEK 并对内容加解密

use std::sync::Arc;

use super::aes_ctr::{AesCtrStream, aes_ctr_decrypt, aes_ctr_encrypt};
use super::cipher_data::{CipherData, Envelope};
use super::master::MasterCipher;
use crate::CosResult;

/// 内容密码器构建器（持有主密钥）
#[derive(Clone)]
pub struct ContentCipherBuilder {
    master: Arc<dyn MasterCipher>,
}

impl ContentCipherBuilder {
    /// 使用任意实现 [`MasterCipher`] 的主密钥构建
    pub fn new(master: impl MasterCipher + 'static) -> Self {
        Self {
            master: Arc::new(master),
        }
    }

    /// 使用共享的 `Arc<dyn MasterCipher>` 构建
    pub fn from_arc(master: Arc<dyn MasterCipher>) -> Self {
        Self { master }
    }

    /// 材料描述（须与加密时一致）
    pub fn mat_desc(&self) -> &str {
        self.master.mat_desc()
    }

    /// 新建随机 CEK/IV 并包装
    pub async fn content_cipher(&self) -> CosResult<ContentCipher> {
        let mut cd = CipherData::random_key_iv()?;
        cd.wrap_algorithm = self.master.wrap_algorithm().to_string();
        cd.mat_desc = self.master.mat_desc().to_string();
        cd.encrypted_key = self.master.encrypt(cd.key()).await?;
        cd.encrypted_iv = self.master.encrypt(cd.iv()).await?;
        Ok(ContentCipher { data: cd })
    }

    /// 从 Envelope 恢复 ContentCipher
    pub async fn content_cipher_env(&self, envelope: Envelope) -> CosResult<ContentCipher> {
        let key = self.master.decrypt(&envelope.cipher_key).await?;
        let iv = self.master.decrypt(&envelope.iv).await?;
        let mut data = CipherData::from_key_iv(key, iv)?;
        data.encrypted_key = envelope.cipher_key;
        data.encrypted_iv = envelope.iv;
        data.wrap_algorithm = envelope.wrap_alg;
        data.cek_algorithm = envelope.cek_alg;
        data.mat_desc = envelope.mat_desc;
        Ok(ContentCipher { data })
    }
}

/// 内容 AES-CTR 密码器
#[derive(Clone)]
pub struct ContentCipher {
    data: CipherData,
}

impl ContentCipher {
    /// 从已有 [`CipherData`] 构造（密钥须已就绪；用于确定性加解密）
    pub fn from_cipher_data(data: CipherData) -> Self {
        Self { data }
    }

    /// 底层密钥材料
    pub fn cipher_data(&self) -> &CipherData {
        &self.data
    }

    /// 对齐长度（16）
    pub fn align_len(&self) -> usize {
        self.data.iv().len()
    }

    /// CTR 密文与明文等长
    pub fn encrypted_len(&self, plain_len: u64) -> u64 {
        plain_len
    }

    /// 加密整段明文
    pub fn encrypt(&self, plaintext: &[u8]) -> CosResult<Vec<u8>> {
        aes_ctr_encrypt(self.data.key(), self.data.iv(), plaintext)
    }

    /// 解密整段密文
    pub fn decrypt(&self, ciphertext: &[u8]) -> CosResult<Vec<u8>> {
        aes_ctr_decrypt(self.data.key(), self.data.iv(), ciphertext)
    }

    /// 构造流式 AES-256-CTR 加解密器（用于边读边加密或边下边解密）
    pub fn stream_cipher(&self) -> AesCtrStream {
        AesCtrStream::new(self.data.key(), self.data.iv())
    }

    /// 克隆并 SeekIV 到指定对象字节偏移
    pub fn clone_seeked(&self, start_pos: u64) -> Self {
        let mut data = self.data.clone();
        data.seek_iv(start_pos);
        Self { data }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::cipher_data::CipherData;

    #[test]
    fn encrypt_matches_std_ctr_vector() {
        let key: Vec<u8> = (1u8..=32).collect();
        let mut iv = vec![0u8; 16];
        for (i, b) in iv.iter_mut().take(8).enumerate() {
            *b = 0xa0 + i as u8;
        }
        iv[8..].copy_from_slice(&0x0000_0000_0001_2345u64.to_be_bytes());
        let cc = ContentCipher::from_cipher_data(CipherData::from_key_iv(key, iv).unwrap());
        let plain = b"hello client-side encryption!!";
        let cipher = cc.encrypt(plain).unwrap();
        assert_eq!(
            hex::encode(&cipher),
            "8927eb207521e085a2abd043b723525717582b189f97a43ccd41e9f965e5"
        );
        assert_eq!(cc.decrypt(&cipher).unwrap(), plain);
    }

    #[test]
    fn multipart_seek_encrypt_matches_std() {
        let key: Vec<u8> = (1u8..=32).collect();
        let mut iv = vec![0u8; 16];
        for (i, b) in iv.iter_mut().take(8).enumerate() {
            *b = 0xa0 + i as u8;
        }
        iv[8..].copy_from_slice(&0x0000_0000_0001_2345u64.to_be_bytes());
        let cc = ContentCipher::from_cipher_data(CipherData::from_key_iv(key, iv).unwrap());
        let part = cc.clone_seeked(16);
        let plain2 = b"0123456789ABCDEFGHIJ";
        let cipher = part.encrypt(plain2).unwrap();
        assert_eq!(
            hex::encode(&cipher),
            "42497c45c8d0eb7b8111c7d50780a762164e207e"
        );
    }
}
