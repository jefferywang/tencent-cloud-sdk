//! 加密元数据、Envelope、CipherData

use std::collections::BTreeMap;

use base64::{Engine, engine::general_purpose::STANDARD as B64};
use secrecy::{ExposeSecret, SecretBox};

use crate::{CosError, CosResult};

/// 内容加密算法标识
pub const CEK_ALG_AES_CTR: &str = "AES/CTR/NoPadding";
/// KMS 包装算法
pub const WRAP_ALG_KMS: &str = "KMS/TencentCloud";
/// 本地 AES-ECB 包装算法
pub const WRAP_ALG_AES_ECB: &str = "AES/ECB/NoPadding";

/// 元数据键（不含 `x-cos-meta-` 前缀，供 [`ObjectPutOptions::metadata`](crate::object::ObjectPutOptions)）
pub const META_KEY: &str = "client-side-encryption-key";
/// IV 密文
pub const META_START: &str = "client-side-encryption-start";
/// CEK 算法
pub const META_CEK_ALG: &str = "client-side-encryption-cek-alg";
/// 包装算法
pub const META_WRAP_ALG: &str = "client-side-encryption-wrap-alg";
/// 材料描述
pub const META_MATDESC: &str = "client-side-encryption-matdesc";
/// 明文 Content-Length
pub const META_UNENCRYPTED_CONTENT_LENGTH: &str =
    "client-side-encryption-unencrypted-content-length";
/// 明文 Content-MD5
pub const META_UNENCRYPTED_CONTENT_MD5: &str = "client-side-encryption-unencrypted-content-md5";
/// 分片总明文大小
pub const META_DATA_SIZE: &str = "client-side-encryption-data-size";
/// 分片 PartSize
pub const META_PART_SIZE: &str = "client-side-encryption-part-size";

pub(crate) const AES_KEY_SIZE: usize = 32;
pub(crate) const IV_SIZE: usize = 16;

/// 单次上传的内容密钥材料
///
/// 明文 CEK 使用 [`SecretBox`] 保护（Drop 时自动 zeroize 清零），
/// `key` 与 `iv` 以定长数组维护长度不变式（32B / 16B）。
pub struct CipherData {
    /// 明文 CEK（32 字节）
    key: SecretBox<[u8; AES_KEY_SIZE]>,
    /// 明文 IV（16 字节：nonce 8 + counter 8 BE）
    iv: [u8; IV_SIZE],
    /// 主密钥包装后的 CEK
    pub(crate) encrypted_key: Vec<u8>,
    /// 主密钥包装后的 IV
    pub(crate) encrypted_iv: Vec<u8>,
    /// 包装算法
    pub(crate) wrap_algorithm: String,
    /// 内容算法
    pub(crate) cek_algorithm: String,
    /// 材料描述
    pub(crate) mat_desc: String,
}

impl Clone for CipherData {
    fn clone(&self) -> Self {
        Self {
            key: SecretBox::new(Box::new(*self.key.expose_secret())),
            iv: self.iv,
            encrypted_key: self.encrypted_key.clone(),
            encrypted_iv: self.encrypted_iv.clone(),
            wrap_algorithm: self.wrap_algorithm.clone(),
            cek_algorithm: self.cek_algorithm.clone(),
            mat_desc: self.mat_desc.clone(),
        }
    }
}

impl CipherData {
    /// 随机生成 CEK/IV
    pub fn random_key_iv() -> CosResult<Self> {
        let mut key = [0u8; AES_KEY_SIZE];
        getrandom::fill(&mut key)
            .map_err(|e| CosError::Internal(format!("getrandom failed: {e}")))?;

        let mut iv = [0u8; IV_SIZE];
        getrandom::fill(&mut iv[..IV_SIZE - 8])
            .map_err(|e| CosError::Internal(format!("getrandom failed: {e}")))?;
        // 低 4 字节随机，高 4 字节为 0，避免 SeekIV 溢出
        let mut n = [0u8; 4];
        getrandom::fill(&mut n)
            .map_err(|e| CosError::Internal(format!("getrandom failed: {e}")))?;
        let counter = u32::from_le_bytes(n) as u64;
        iv[IV_SIZE - 8..].copy_from_slice(&counter.to_be_bytes());

        Ok(Self {
            key: SecretBox::new(Box::new(key)),
            iv,
            encrypted_key: Vec::new(),
            encrypted_iv: Vec::new(),
            wrap_algorithm: String::new(),
            cek_algorithm: CEK_ALG_AES_CTR.to_string(),
            mat_desc: String::new(),
        })
    }

    /// 明文 CEK（32 字节）
    pub fn key(&self) -> &[u8; AES_KEY_SIZE] {
        self.key.expose_secret()
    }

    /// 明文 IV（16 字节）
    pub fn iv(&self) -> &[u8; IV_SIZE] {
        &self.iv
    }

    /// 主密钥包装后的 CEK
    pub fn encrypted_key(&self) -> &[u8] {
        &self.encrypted_key
    }

    /// 主密钥包装后的 IV
    pub fn encrypted_iv(&self) -> &[u8] {
        &self.encrypted_iv
    }

    /// 包装算法
    pub fn wrap_algorithm(&self) -> &str {
        &self.wrap_algorithm
    }

    /// 内容算法
    pub fn cek_algorithm(&self) -> &str {
        &self.cek_algorithm
    }

    /// 材料描述
    pub fn mat_desc(&self) -> &str {
        &self.mat_desc
    }

    fn counter(&self) -> u64 {
        let mut buf = [0u8; 8];
        buf.copy_from_slice(&self.iv[IV_SIZE - 8..]);
        u64::from_be_bytes(buf)
    }

    fn set_counter(&mut self, counter: u64) {
        self.iv[IV_SIZE - 8..].copy_from_slice(&counter.to_be_bytes());
    }

    /// 按对象字节偏移推进 CTR（`start_pos / iv_len`）
    pub fn seek_iv(&mut self, start_pos: u64) {
        self.set_counter(self.counter().wrapping_add(start_pos / IV_SIZE as u64));
    }

    /// 使用给定明文 CEK/IV 构造（测试与确定性加密）
    pub fn from_key_iv(key: Vec<u8>, iv: Vec<u8>) -> CosResult<Self> {
        let key_len = key.len();
        let key: [u8; AES_KEY_SIZE] = key.try_into().map_err(|_| {
            CosError::InvalidParameter(format!("CEK must be {AES_KEY_SIZE} bytes, got {key_len}"))
        })?;
        let iv_len = iv.len();
        let iv: [u8; IV_SIZE] = iv.try_into().map_err(|_| {
            CosError::InvalidParameter(format!("IV must be {IV_SIZE} bytes, got {iv_len}"))
        })?;
        Ok(Self {
            key: SecretBox::new(Box::new(key)),
            iv,
            encrypted_key: Vec::new(),
            encrypted_iv: Vec::new(),
            wrap_algorithm: String::new(),
            cek_algorithm: CEK_ALG_AES_CTR.to_string(),
            mat_desc: String::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::aes_ctr::aes_ctr_encrypt;
    use crate::crypto::aes_master::AesMasterCipher;

    fn fixed_key_iv() -> (Vec<u8>, Vec<u8>) {
        let key: Vec<u8> = (1u8..=32).collect();
        let mut iv = vec![0u8; 16];
        for (i, b) in iv.iter_mut().take(8).enumerate() {
            *b = 0xa0 + i as u8;
        }
        iv[8..].copy_from_slice(&0x0000_0000_0001_2345u64.to_be_bytes());
        (key, iv)
    }

    #[test]
    fn seek_iv_matches_std() {
        let (key, iv) = fixed_key_iv();
        let mut cd = CipherData::from_key_iv(key, iv).unwrap();
        cd.seek_iv(16); // partNumber=2, part_size=16
        assert_eq!(hex::encode(cd.iv()), "a0a1a2a3a4a5a6a70000000000012346");
    }

    #[test]
    fn seeked_ctr_matches_std_vector() {
        let (key, iv) = fixed_key_iv();
        let mut cd = CipherData::from_key_iv(key.clone(), iv).unwrap();
        cd.seek_iv(16);
        let plain2 = b"0123456789ABCDEFGHIJ";
        let cipher = aes_ctr_encrypt(cd.key(), cd.iv(), plain2).unwrap();
        assert_eq!(
            hex::encode(&cipher),
            "42497c45c8d0eb7b8111c7d50780a762164e207e"
        );
    }

    #[test]
    fn crypto_metadata_base64_matches_std() {
        let (key, iv) = fixed_key_iv();
        let master = AesMasterCipher::new([0x5a; 32]);
        let mut cd = CipherData::from_key_iv(key, iv).unwrap();
        cd.wrap_algorithm = WRAP_ALG_AES_ECB.to_string();
        cd.encrypted_key = master.encrypt_sync(cd.key()).unwrap();
        cd.encrypted_iv = master.encrypt_sync(cd.iv()).unwrap();
        let meta = crypto_metadata(&cd);
        assert_eq!(
            meta.get(META_KEY).map(String::as_str),
            Some("AV+QNx4nlp7mkdtcBtWKCpnocNKZ736yOnCnZ+8iDik=")
        );
        assert_eq!(
            meta.get(META_START).map(String::as_str),
            Some("kkqyZs11AHfZxPYp38e8XA==")
        );
        assert_eq!(
            meta.get(META_WRAP_ALG).map(String::as_str),
            Some(WRAP_ALG_AES_ECB)
        );
        assert_eq!(
            meta.get(META_CEK_ALG).map(String::as_str),
            Some(CEK_ALG_AES_CTR)
        );
    }
}

/// 从对象响应头解析的加密信封
#[derive(Debug, Clone, Default)]
pub struct Envelope {
    /// Base64 解码后的 CEK 密文（原始 blob，供 MasterCipher::decrypt）
    pub cipher_key: Vec<u8>,
    /// Base64 解码后的 IV 密文
    pub iv: Vec<u8>,
    /// 材料描述
    pub mat_desc: String,
    /// 包装算法
    pub wrap_alg: String,
    /// 内容算法
    pub cek_alg: String,
}

impl Envelope {
    /// 信封是否完整
    pub fn is_valid(&self) -> bool {
        !self.cipher_key.is_empty()
            && !self.iv.is_empty()
            && !self.wrap_alg.is_empty()
            && !self.cek_alg.is_empty()
    }
}

/// 将 CipherData 写入 `x-cos-meta-*` 元数据 map（键不含前缀）
pub fn crypto_metadata(cd: &CipherData) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    m.insert(META_KEY.to_string(), B64.encode(&cd.encrypted_key));
    m.insert(META_START.to_string(), B64.encode(&cd.encrypted_iv));
    m.insert(META_WRAP_ALG.to_string(), cd.wrap_algorithm.clone());
    m.insert(META_CEK_ALG.to_string(), cd.cek_algorithm.clone());
    if !cd.mat_desc.is_empty() {
        m.insert(META_MATDESC.to_string(), cd.mat_desc.clone());
    }
    m
}

/// 合并加密元数据到已有 metadata
pub fn merge_crypto_metadata(
    existing: &mut Option<BTreeMap<String, String>>,
    crypto: BTreeMap<String, String>,
) {
    let map = existing.get_or_insert_with(BTreeMap::new);
    map.extend(crypto);
}
