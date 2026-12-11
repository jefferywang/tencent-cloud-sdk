//! AES-256-CTR 内容加解密

use aes::Aes256;
use cipher::{KeyIvInit, StreamCipher};
use ctr::Ctr128BE;

use crate::CosError;
use crate::CosResult;

type Aes256Ctr = Ctr128BE<Aes256>;

/// 流式 AES-256-CTR 加解密状态机（支持跨 chunk 连续加解密）
pub struct AesCtrStream {
    inner: Aes256Ctr,
}

impl AesCtrStream {
    /// 使用 32 字节密钥与 16 字节 IV 创建流式密码器
    pub fn new(key: &[u8; 32], iv: &[u8; 16]) -> Self {
        Self {
            inner: Aes256Ctr::new(key.into(), iv.into()),
        }
    }

    /// 原地对当前 chunk 执行密钥流异或（加密与解密相同）
    pub fn apply_keystream(&mut self, data: &mut [u8]) {
        self.inner.apply_keystream(data);
    }
}

/// 用给定 CEK/IV 对数据做 AES-256-CTR（原地 XOR，密文长度=明文长度）
pub fn aes_ctr_xor(key: &[u8], iv: &[u8], data: &mut [u8]) -> CosResult<()> {
    let key: &[u8; 32] = key.try_into().map_err(|_| {
        CosError::InvalidParameter(format!("AES-CTR key must be 32 bytes, got {}", key.len()))
    })?;
    let iv: &[u8; 16] = iv.try_into().map_err(|_| {
        CosError::InvalidParameter(format!("AES-CTR IV must be 16 bytes, got {}", iv.len()))
    })?;
    let mut cipher = Aes256Ctr::new(key.into(), iv.into());
    cipher.apply_keystream(data);
    Ok(())
}

/// 加密：返回新缓冲区
pub fn aes_ctr_encrypt(key: &[u8], iv: &[u8], plaintext: &[u8]) -> CosResult<Vec<u8>> {
    let mut out = plaintext.to_vec();
    aes_ctr_xor(key, iv, &mut out)?;
    Ok(out)
}

/// 解密（CTR 对称）
pub fn aes_ctr_decrypt(key: &[u8], iv: &[u8], ciphertext: &[u8]) -> CosResult<Vec<u8>> {
    aes_ctr_encrypt(key, iv, ciphertext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let key = [7u8; 32];
        let iv = [3u8; 16];
        let plain = b"hello client-side encryption!";
        let cipher = aes_ctr_encrypt(&key, &iv, plain).unwrap();
        assert_ne!(&cipher, plain);
        assert_eq!(cipher.len(), plain.len());
        let back = aes_ctr_decrypt(&key, &iv, &cipher).unwrap();
        assert_eq!(back, plain);
    }

    /// 与标准 AES-256-CTR（`crypto/cipher.NewCTR`）固定向量一致
    #[test]
    fn matches_std_ctr_vector() {
        let key: Vec<u8> = (1u8..=32).collect();
        let mut iv = [0u8; 16];
        for (i, b) in iv.iter_mut().take(8).enumerate() {
            *b = 0xa0 + i as u8;
        }
        iv[8..].copy_from_slice(&0x0000_0000_0001_2345u64.to_be_bytes());
        let plain = b"hello client-side encryption!!";
        let cipher = aes_ctr_encrypt(&key, &iv, plain).unwrap();
        assert_eq!(
            hex::encode(&cipher),
            "8927eb207521e085a2abd043b723525717582b189f97a43ccd41e9f965e5"
        );
    }

    #[test]
    fn stream_cipher_matches_oneshot_across_arbitrary_chunks() {
        let key = [0x42u8; 32];
        let iv = [0x11u8; 16];
        let plain: Vec<u8> = (0..1000).map(|i| (i % 251) as u8).collect();
        let expected = aes_ctr_encrypt(&key, &iv, &plain).unwrap();

        let mut enc_stream = AesCtrStream::new(&key, &iv);
        let mut chunked_cipher = Vec::with_capacity(plain.len());
        for chunk in plain.chunks(13) {
            let mut buf = chunk.to_vec();
            enc_stream.apply_keystream(&mut buf);
            chunked_cipher.extend_from_slice(&buf);
        }
        assert_eq!(chunked_cipher, expected);

        let mut dec_stream = AesCtrStream::new(&key, &iv);
        let mut chunked_plain = Vec::with_capacity(plain.len());
        for chunk in chunked_cipher.chunks(29) {
            let mut buf = chunk.to_vec();
            dec_stream.apply_keystream(&mut buf);
            chunked_plain.extend_from_slice(&buf);
        }
        assert_eq!(chunked_plain, plain);
    }
}
