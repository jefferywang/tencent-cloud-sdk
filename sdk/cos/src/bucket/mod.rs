//! 存储桶（Bucket）服务
//!
//! 通过 [`CosClient::bucket`](crate::CosClient::bucket) 获取。需配置 `bucket_url`
//! （[`BaseUrl::from_bucket_info`](crate::BaseUrl::from_bucket_info) 会自动设置）。
//!
//! # 能力清单
//!
//! | 类别 | 方法 |
//! |------|------|
//! | 桶基础 | [`put`](BucketService::put) / [`put_rapid`](BucketService::put_rapid) / [`head`](BucketService::head) / [`is_exist`](BucketService::is_exist) / [`get_location`](BucketService::get_location) / [`delete`](BucketService::delete) / [`get_object_list`](BucketService::get_object_list) / [`get_object_versions`](BucketService::get_object_versions) / [`create_session`](BucketService::create_session) / [`get_meta`](BucketService::get_meta) |
//! | ACL / Policy / Tag | [`get_acl`](BucketService::get_acl) / [`put_acl`](BucketService::put_acl) / [`get_policy`](BucketService::get_policy) / [`put_policy`](BucketService::put_policy) / [`delete_policy`](BucketService::delete_policy) / [`get_tagging`](BucketService::get_tagging) / [`put_tagging`](BucketService::put_tagging) / [`delete_tagging`](BucketService::delete_tagging) |
//! | CORS / Referer / Website / Origin / Domain | [`put_cors`](BucketService::put_cors) / [`get_cors`](BucketService::get_cors) / [`delete_cors`](BucketService::delete_cors) / [`put_referer`](BucketService::put_referer) / [`get_referer`](BucketService::get_referer) / [`put_website`](BucketService::put_website) / [`get_website`](BucketService::get_website) / [`delete_website`](BucketService::delete_website) / [`put_origin`](BucketService::put_origin) / [`get_origin`](BucketService::get_origin) / [`delete_origin`](BucketService::delete_origin) / [`put_domain`](BucketService::put_domain) / [`get_domain`](BucketService::get_domain) / [`delete_domain`](BucketService::delete_domain) |
//! | 生命周期 / 清单 / 智能分层 | [`put_lifecycle`](BucketService::put_lifecycle) / [`get_lifecycle`](BucketService::get_lifecycle) / [`delete_lifecycle`](BucketService::delete_lifecycle) / [`put_inventory`](BucketService::put_inventory) / [`get_inventory`](BucketService::get_inventory) / [`list_inventory`](BucketService::list_inventory) / [`delete_inventory`](BucketService::delete_inventory) / [`post_inventory`](BucketService::post_inventory) / [`put_intelligent_tiering`](BucketService::put_intelligent_tiering) 等 |
//! | 事件通知 | [`put_notification`](BucketService::put_notification) / [`get_notification`](BucketService::get_notification) / [`delete_notification`](BucketService::delete_notification) |
//! | 版本 / 复制 / 日志 / 加速 / 加密 / 对象锁定 | [`put_versioning`](BucketService::put_versioning) / [`get_versioning`](BucketService::get_versioning) / [`put_replication`](BucketService::put_replication) / [`get_replication`](BucketService::get_replication) / [`delete_replication`](BucketService::delete_replication) / [`put_logging`](BucketService::put_logging) / [`get_logging`](BucketService::get_logging) / [`put_accelerate`](BucketService::put_accelerate) / [`get_accelerate`](BucketService::get_accelerate) / [`put_encryption`](BucketService::put_encryption) / [`get_encryption`](BucketService::get_encryption) / [`delete_encryption`](BucketService::delete_encryption) / [`put_object_lock`](BucketService::put_object_lock) / [`get_object_lock`](BucketService::get_object_lock) |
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
//! // 判断桶是否存在，并列举对象
//! let _exists = client.bucket().is_exist().await?;
//! let list = client.bucket().get_object_list(None).await?;
//! println!("key count ≈ {}", list.data.contents.len());
//! # Ok(())
//! # }
//! ```
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/7751>

mod access;
mod basic;
mod data;
mod lifecycle;
mod meta;
mod notification;
mod types;
mod validate;

pub use types::*;

use crate::CosClient;

/// 存储桶服务
///
/// 通过 [`CosClient::bucket`](crate::CosClient::bucket) 获取。
pub struct BucketService<'a> {
    pub(crate) client: &'a CosClient,
}
