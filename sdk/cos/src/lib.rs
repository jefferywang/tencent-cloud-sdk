//! 腾讯云对象存储（COS）Rust SDK。
//!
//! 本 crate 提供异步客户端 [`CosClient`]，覆盖账号（Service）、存储桶（Bucket）、
//! 对象（Object）、批量处理（Batch）以及数据万象（CI）等常用能力。
//!
//! # 快速开始
//!
//! ```no_run
//! use tencent_cloud_cos::{BaseUrl, CosClient, Credential, Region};
//!
//! # async fn example() -> tencent_cloud_cos::CosResult<()> {
//! let credential = Credential::builder()
//!     .secret_id("AKIDxxxxxxxx")
//!     .secret_key("xxxxxxxx")
//!     .build();
//!
//! // `from_bucket_info` 会同时配置 bucket / ci 域名
//! let base_url = BaseUrl::from_bucket_info("examplebucket-1250000000", Region::Shanghai, true)?;
//!
//! let client = CosClient::builder()
//!     .credential(credential)
//!     .base_url(base_url)
//!     .build()?;
//!
//! // 上传对象
//! client
//!     .object()
//!     .put("hello.txt", b"hello cos".as_slice(), None)
//!     .await?;
//!
//! // 下载对象（enable_crc 时 `bytes`/`text` 会校验 CRC64）
//! let resp = client.object().get("hello.txt", None).await?;
//! let _bytes = resp.bytes().await?;
//! # Ok(())
//! # }
//! ```
//!
//! # 模块导航
//!
//! | 模块 | 入口 | Feature | 说明 |
//! |------|------|---------|------|
//! | [`service`] | [`CosClient::service`] | 默认 | 账号级 API（列桶等） |
//! | [`bucket`] | [`CosClient::bucket`] | 默认 | 存储桶配置与管理 |
//! | [`object`] | [`CosClient::object`] | 默认 | 对象读写、分片、Select、ACL/Tag |
//! | `crypto` | `crypto::CryptoClient` | `crypto` / `crypto-kms` | 客户端加密上传 / 下载（AES / KMS） |
//! | `batch` | `CosClient::batch` | `batch` | 批量处理任务 |
//! | `ci` | `CosClient::ci` | `ci` | 数据万象：媒体工作流、内容审核等 |
//! | `vector` | `CosClient::vector` | `vector` | 向量存储 |
//!
//! # Feature Flags
//!
//! - `rustls`（默认）：使用 `rustls` 作为 TLS 后端。
//! - `native-tls`：使用系统原生 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false`。
//! - `ci` / `vector` / `batch`：按需启用对应业务模块。
//! - `crypto`：启用客户端加密（AES-256-CTR + 本地 AES 主密钥）。
//! - `crypto-kms`：启用客户端加密并支持腾讯云 KMS 主密钥（隐含 `crypto`）。
//! - `full`：一键启用全部可选业务模块（`ci`、`vector`、`batch`、`crypto-kms`）。
//! - `tracing`：在请求发送链路产生脱敏后的 `tracing` span 与事件；默认关闭，零开销。
//! - `reqwest`：打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client`。默认关闭。
//!
//! # 设计要点
//!
//! - **Builder + Validate**：复杂请求体多用 `bon::Builder`；调用前可通过 [`Validate`] 做参数校验。
//! - **多 Host**：[`BaseUrl`] 分别维护 service / bucket / ci / batch 域名。
//!   访问另一个 bucket 时，用 [`CosClient::clone_with_bucket`] 克隆出新客户端。
//! - **统一错误**：公开 API 返回 [`CosResult`] / [`CosError`]（`#[non_exhaustive]`）；[`BaseUrl`] 构造器返回 `CosResult` 不对外部输入 panic。
//! - **流式与传输可靠性**：下载支持带 CRC64 校验的 [`object::ObjectGetResponse::into_bytes_stream`]；断点续传采用临时文件 + `rename` 原子写并在分片失效时自动降级重传；重试支持 429/`Retry-After`、幂等性区分与 jitter。可选 [`CosConfig::max_elapsed`] 只约束重试预算，当前正在进行的大文件上传 / 下载不会被该预算中途打断。
//! - **可扩展客户端加密**：启用 `crypto`/`crypto-kms` 后，可通过 `MasterCipher` trait 接入自定义 KMS/HSM，支持流式加解密与 `If-Match` 防 TOCTOU。
//! - **可选 tracing**：启用 feature `tracing` 后，在请求发送链路输出脱敏后的 span 与事件。
//! - **HTTP 传输**：默认按 [`CosConfig`] 复用进程内共享客户端；也可通过 [`CosClientBuilder::http_client`] 注入自定义客户端，或通过 [`CosClientBuilder::proxy`] 设置代理。相同超时、代理和 User-Agent 的 COS 客户端会共用连接池。
//! - **凭证热更新**：[`Clone`] 后的 [`CosClient`] 共享同一凭证槽。跨客户端共享时，用
//!   [`CosClient::credential_handle`] 取出 [`CredentialHandle`]，再交给
//!   [`CosClientBuilder::credential_handle`]。随后任意一方 [`CosClient::set_credential`]，
//!   共享方的后续请求都会使用新凭证。两次分别传入 [`Credential`]
//!   会得到两份独立 handle。详见 [`CosClient`]。
//! - **公共类型**：[`Credential`]、[`CredentialHandle`]、[`Region`] 由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。
//!
//! # 相关文档
//!
//! - COS 产品文档：<https://cloud.tencent.com/document/product/436>
//! - 数据万象（CI）：<https://cloud.tencent.com/document/product/460>

#![warn(missing_docs)]

#[cfg(all(feature = "rustls", feature = "native-tls"))]
compile_error!(
    "features `rustls` and `native-tls` are mutually exclusive; enable `native-tls` with `default-features = false`"
);

#[cfg(not(any(feature = "rustls", feature = "native-tls")))]
compile_error!("enable either feature `rustls` or `native-tls`");

#[cfg(feature = "batch")]
pub mod batch;
pub mod bucket;
#[cfg(feature = "ci")]
pub mod ci;
mod client;
mod common;
#[cfg(feature = "crypto")]
pub mod crypto;
mod error;
pub(crate) mod helper;
pub mod object;
pub mod service;
#[cfg(feature = "tracing")]
pub(crate) mod telemetry;
#[cfg(feature = "vector")]
pub mod vector;

pub use client::{CosClient, CosClientBuilder, CredentialHandle};
pub use common::*;
pub use error::*;
pub use helper::{decode_uri_component, format_range, url_safe_base64};
/// 重新导出 common 凭证类型。与 [`tencent_cloud_common::Credential`] 是同一类型。
pub use tencent_cloud_common::Credential;
/// 重新导出 common HTTP 客户端包装。注入自定义连接池时使用该类型。
pub use tencent_cloud_common::HttpClient;
/// 重新导出 common 错误类型。`CosError::Kms` 会保留该类型，便于读取错误码和 `RequestId`。
pub use tencent_cloud_common::SdkError;
/// 重新导出 common 传输层错误。`CosError::Http` 携带该类型。
pub use tencent_cloud_common::{TransportError, TransportErrorKind};

pub(crate) use common::{from_xml_response, header_string, is_json_media_type, is_xml_media_type};
pub(crate) use error::{is_cos_error_xml, reject_cos_error_xml, xml_root_is};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reexports_common_credential_types() {
        fn same_credential(credential: Credential) -> tencent_cloud_common::Credential {
            credential
        }
        fn same_region(region: Region) -> tencent_cloud_common::Region {
            region
        }
        fn same_handle(handle: CredentialHandle) -> tencent_cloud_common::CredentialHandle {
            handle
        }

        let credential = same_credential(Credential::new("id", "key"));
        let _ = same_region(Region::Guangzhou);
        let _ = same_handle(credential.into_handle());
        assert_eq!(
            std::any::TypeId::of::<Credential>(),
            std::any::TypeId::of::<tencent_cloud_common::Credential>()
        );
        assert_eq!(
            std::any::TypeId::of::<Region>(),
            std::any::TypeId::of::<tencent_cloud_common::Region>()
        );
        assert_eq!(
            std::any::TypeId::of::<CredentialHandle>(),
            std::any::TypeId::of::<tencent_cloud_common::CredentialHandle>()
        );
    }
}
