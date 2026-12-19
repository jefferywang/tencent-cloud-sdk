//! 明文 / 密文字段的 Base64 辅助方法（不改变线上 JSON 字段名）。

use secrecy::ExposeSecret;
use tencent_cloud_common::SdkResult;

use crate::{
    DecryptResponse, EncryptByWhiteBoxRequest, EncryptByWhiteBoxResponse, EncryptRequest,
    GenerateDataKeyResponse, GenerateRandomResponse, GetDataKeyPlaintextResponse,
    PostQuantumCryptoDecryptResponse, PostQuantumCryptoEncryptRequest, util,
};

impl EncryptRequest {
    /// 用原始字节设置 `plaintext`（内部做标准 Base64 编码）。
    pub fn from_plaintext_bytes(key_id: impl Into<String>, plaintext: &[u8]) -> Self {
        Self {
            key_id: key_id.into(),
            plaintext: util::encode_standard(plaintext).into(),
            encryption_context: None,
        }
    }

    /// 将原始字节写入已有请求的 `plaintext` 字段。
    pub fn set_plaintext_from_bytes(&mut self, plaintext: &[u8]) {
        self.plaintext = util::encode_standard(plaintext).into();
    }
}

impl EncryptByWhiteBoxRequest {
    /// 用原始字节设置 `plain_text`（内部 Base64 编码）。
    pub fn from_plaintext_bytes(key_id: impl Into<String>, plaintext: &[u8]) -> Self {
        Self {
            key_id: key_id.into(),
            plain_text: util::encode_standard(plaintext).into(),
            initialization_vector: None,
        }
    }

    /// 将原始字节写入 `plain_text`。
    pub fn set_plaintext_from_bytes(&mut self, plaintext: &[u8]) {
        self.plain_text = util::encode_standard(plaintext).into();
    }
}

impl PostQuantumCryptoEncryptRequest {
    /// 用原始字节设置 `plain_text`（内部 Base64 编码）。
    pub fn from_plaintext_bytes(key_id: impl Into<String>, plaintext: &[u8]) -> Self {
        Self {
            key_id: key_id.into(),
            plain_text: util::encode_standard(plaintext).into(),
        }
    }

    /// 将原始字节写入 `plain_text`。
    pub fn set_plaintext_from_bytes(&mut self, plaintext: &[u8]) {
        self.plain_text = util::encode_standard(plaintext).into();
    }
}

impl GenerateRandomResponse {
    /// 解码 `plaintext` 字段得到原始随机字节。
    pub fn plaintext_bytes(&self) -> SdkResult<Vec<u8>> {
        util::decode_standard(self.plaintext.expose_secret())
    }
}

impl DecryptResponse {
    /// 解码 `plaintext` 字段得到原始明文。
    ///
    /// 若请求时提供了 `EncryptionPublicKey`，返回值是再用该公钥加密后的密文，需调用方二次解密。
    pub fn plaintext_bytes(&self) -> SdkResult<Vec<u8>> {
        util::decode_standard(self.plaintext.expose_secret())
    }
}

impl GetDataKeyPlaintextResponse {
    /// 解码 `plaintext` 字段。
    pub fn plaintext_bytes(&self) -> SdkResult<Vec<u8>> {
        util::decode_standard(self.plaintext.expose_secret())
    }
}

impl GenerateDataKeyResponse {
    /// 解码 `plaintext` 字段得到 DataKey 明文（或公钥二次加密后的密文）。
    pub fn plaintext_bytes(&self) -> SdkResult<Vec<u8>> {
        util::decode_standard(self.plaintext.expose_secret())
    }
}

impl PostQuantumCryptoDecryptResponse {
    /// 解码官方字段 `PlainText`。
    pub fn plaintext_bytes(&self) -> SdkResult<Vec<u8>> {
        util::decode_standard(self.plain_text.expose_secret())
    }
}

impl EncryptByWhiteBoxResponse {
    /// 解码 `CipherText` 字段。
    pub fn ciphertext_bytes(&self) -> SdkResult<Vec<u8>> {
        util::decode_standard(self.cipher_text.expose_secret())
    }

    /// 解码初始化向量。
    pub fn initialization_vector_bytes(&self) -> SdkResult<Vec<u8>> {
        util::decode_standard(&self.initialization_vector)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_from_plaintext_bytes() {
        let req = EncryptRequest::from_plaintext_bytes("k1", b"test\n");
        assert_eq!(req.key_id, "k1");
        assert_eq!(req.plaintext.expose_secret(), "dGVzdAo=");
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"Plaintext\":\"dGVzdAo=\""));
    }

    #[test]
    fn decrypt_response_plaintext_bytes() {
        let resp = DecryptResponse {
            key_id: "k".into(),
            plaintext: "dGVzdAo=".into(),
        };
        assert_eq!(resp.plaintext_bytes().unwrap(), b"test\n");
    }
}
