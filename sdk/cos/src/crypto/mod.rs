//! 客户端加密（Client-Side Encryption）
//!
//! 内容使用 **AES-256-CTR**（`AES/CTR/NoPadding`），CEK/IV 由 [`MasterCipher`] 包装后
//! 写入 `x-cos-meta-client-side-encryption-*` 元数据。相同 CEK/IV/明文会产生相同密文；
//! 分片上传按 `SeekIV((partNumber-1)*PartSize)` 推进计数器。
//!
//! # 能力
//!
//! | 方法 | 说明 |
//! |------|------|
//! | [`CryptoObjectService::put`] / [`put_file`](CryptoObjectService::put_file) | 加密上传 |
//! | [`CryptoObjectService::get`] / [`get_to_file`](CryptoObjectService::get_to_file) | 解密下载 |
//! | [`initiate_multipart_upload`](CryptoObjectService::initiate_multipart_upload) / [`upload_part`](CryptoObjectService::upload_part) | 加密分片 |
//! | [`upload`](CryptoObjectService::upload) / [`multi_upload`](CryptoObjectService::multi_upload) | 高层加密上传 |
//! | [`download`](CryptoObjectService::download) | 高层加密下载 |
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/55820>

mod aes_ctr;
mod aes_master;
mod cipher_data;
mod content;
#[cfg(feature = "crypto-kms")]
mod kms;
mod master;
mod object;
mod transfer;

pub use aes_ctr::AesCtrStream;
pub use aes_master::AesMasterCipher;
pub use cipher_data::{
    CEK_ALG_AES_CTR, META_CEK_ALG, META_DATA_SIZE, META_KEY, META_MATDESC, META_PART_SIZE,
    META_START, META_UNENCRYPTED_CONTENT_LENGTH, META_UNENCRYPTED_CONTENT_MD5, META_WRAP_ALG,
    WRAP_ALG_AES_ECB, WRAP_ALG_KMS,
};
pub use content::{ContentCipher, ContentCipherBuilder};
#[cfg(feature = "crypto-kms")]
pub use kms::KmsMasterCipher;
pub use master::{BoxFuture, MasterCipher};
pub use object::{CryptoClient, CryptoContext, CryptoObjectService};
pub use transfer::CryptoUploadOptions;
