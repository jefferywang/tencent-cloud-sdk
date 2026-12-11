//! 腾讯云对象存储（COS）Rust SDK。
//!
//! 本 crate 提供异步客户端 [`CosClient`]，覆盖账号（Service）、存储桶（Bucket）、
//! 对象（Object）、批量处理（Batch）以及数据万象（CI）等常用能力。
//!
//! # 快速开始
//!
//! ```no_run
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_cos::{BaseUrl, CosClient, Region};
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
//! | 模块 | 入口 | 说明 |
//! |------|------|------|
//! | [`service`] | [`CosClient::service`] | 账号级 API（列桶等） |
//! | [`bucket`] | [`CosClient::bucket`] | 存储桶配置与管理 |
//! | [`object`] | [`CosClient::object`] | 对象读写、分片、Select、ACL/Tag |
//! | [`crypto`] | [`crypto::CryptoClient`] | 客户端加密上传 / 下载 |
//! | [`batch`] | [`CosClient::batch`] | 批量处理任务 |
//! | [`ci`] | [`CosClient::ci`] | 数据万象：媒体工作流、内容审核等 |
//!
//! # 设计要点
//!
//! - **Builder + Validate**：复杂请求体多用 `bon::Builder`；调用前可通过 [`Validate`] 做参数校验。
//! - **多 Host**：[`BaseUrl`] 分别维护 service / bucket / ci / batch 域名。
//! - **统一错误**：公开 API 返回 [`CosResult`] / [`CosError`]。
//! - **可选 tracing**：启用 feature `tracing` 后，在请求发送链路输出 span 与事件。
//! - **凭证**：[`Credential`](tencent_cloud_common::Credential) 来自 `tencent-cloud-common`，与其它产品 crate 共用，本 crate 不再导出。
//!
//! # 相关文档
//!
//! - COS 产品文档：<https://cloud.tencent.com/document/product/436>
//! - 数据万象（CI）：<https://cloud.tencent.com/document/product/460>

#![warn(missing_docs)]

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
