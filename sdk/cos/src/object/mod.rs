//! 对象（Object）服务
//!
//! 通过 [`CosClient::object`](crate::CosClient::object) 获取。需在 [`BaseUrl`](crate::BaseUrl)
//! 中配置 `bucket_url`（[`BaseUrl::from_bucket_info`](crate::BaseUrl::from_bucket_info) 会自动设置）。
//!
//! # 能力清单
//!
//! | 类别 | 方法 |
//! |------|------|
//! | 读写 | [`ObjectService::get`] / [`get_to_file`](ObjectService::get_to_file) / [`put`](ObjectService::put) / [`put_file`](ObjectService::put_file) / [`put_from_url`](ObjectService::put_from_url) / [`append`](ObjectService::append) / [`upload`](ObjectService::upload) / [`download`](ObjectService::download) / [`head`](ObjectService::head) / [`is_exist`](ObjectService::is_exist) / [`delete`](ObjectService::delete) / [`delete_multiple`](ObjectService::delete_multiple) / [`copy`](ObjectService::copy) / [`multi_copy`](ObjectService::multi_copy) / [`post`](ObjectService::post) / [`post_file`](ObjectService::post_file) / [`rename`](ObjectService::rename) / [`put_symlink`](ObjectService::put_symlink) / [`get_symlink`](ObjectService::get_symlink) |
//! | 异步拉取 | [`put_fetch_task`](ObjectService::put_fetch_task) / [`get_fetch_task`](ObjectService::get_fetch_task) |
//! | 归档 / 锁定 | [`ObjectService::restore`] / [`get_retention`](ObjectService::get_retention) / [`put_retention`](ObjectService::put_retention) |
//! | Select | [`ObjectService::select`] / [`select_stream`](ObjectService::select_stream) / [`select_to_file`](ObjectService::select_to_file) |
//! | 分片 | [`initiate_multipart_upload`](ObjectService::initiate_multipart_upload) / [`upload_part`](ObjectService::upload_part) / [`upload_part_file`](ObjectService::upload_part_file) / [`upload_part_copy`](ObjectService::upload_part_copy) / [`complete_multipart_upload`](ObjectService::complete_multipart_upload) / [`complete_multipart_upload_with_head`](ObjectService::complete_multipart_upload_with_head) / [`abort_multipart_upload`](ObjectService::abort_multipart_upload) / [`list_multipart_uploads`](ObjectService::list_multipart_uploads) / [`list_parts`](ObjectService::list_parts) |
//! | ACL / Tag | [`get_acl`](ObjectService::get_acl) / [`put_acl`](ObjectService::put_acl) / [`get_tagging`](ObjectService::get_tagging) / [`put_tagging`](ObjectService::put_tagging) / [`delete_tagging`](ObjectService::delete_tagging) |
//! | 预签名 | [`get_presigned_url`](ObjectService::get_presigned_url) / [`get_session_presigned_url`](ObjectService::get_session_presigned_url) |
//! | 其它 | [`get_object_url`](ObjectService::get_object_url) / [`options`](ObjectService::options) |
//!
//! # 简单用法
//!
//! ```no_run
//! use tencent_cloud_common::Credential;
//! use tencent_cloud_cos::{BaseUrl, CosClient, Region};
//!
//! # async fn example() -> tencent_cloud_cos::CosResult<()> {
//! let client = CosClient::builder()
//!     .credential(
//!         Credential::builder()
//!             .secret_id("AKIDxxxxxxxx")
//!             .secret_key("xxxxxxxx")
//!             .build(),
//!     )
//!     .base_url(BaseUrl::from_bucket_info(
//!         "examplebucket-1250000000",
//!         Region::Shanghai,
//!         true,
//!     )?)
//!     .build()?;
//!
//! client
//!     .object()
//!     .put("hello.txt", b"hello cos".as_slice(), None)
//!     .await?;
//!
//! let resp = client.object().get("hello.txt", None).await?;
//! let _bytes = resp.bytes().await?; // enable_crc 时自动校验 CRC64
//! # Ok(())
//! # }
//! ```
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/7749>

mod acl;
mod api;
mod fetch;
mod get_response;
mod multipart;
mod return_body;
mod select;
mod transfer;
mod types;
mod validate;

pub use get_response::*;
pub use multipart::*;
pub use return_body::*;
pub use select::*;
pub use transfer::*;
pub use types::*;

use crate::CosClient;

/// 对象服务
///
/// 通过 [`CosClient::object`](crate::CosClient::object) 获取。
pub struct ObjectService<'a> {
    pub(crate) client: &'a CosClient,
}
