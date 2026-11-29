//! # 腾讯云密钥管理系统（KMS）Rust SDK
//!
//! 本 crate 提供了腾讯云 [密钥管理系统 KMS](https://cloud.tencent.com/document/product/573)
//! 的 Rust 客户端封装。接口版本固定为 `2019-01-18`，走云 API 3.0（TC3）。
//!
//! ## Region 设计说明
//!
//! KMS 主密钥按地域隔离，公共参数 `Region` 为必填：
//!
//! - 创建 [`Client`] 时传入业务 [`Region`](tencent_cloud_common::Region)，SDK 会注入每次请求
//! - 默认接入就近域名 `kms.tencentcloudapi.com`（仅非金融区）
//! - 锁定地域节点或访问金融区时使用 [`Client::new_with_region`]
//!
//! 请求结构见：<https://cloud.tencent.com/document/product/573/34405>
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_common::{Credential, Region};
//! use tencent_cloud_kms::{Client, GenerateRandomRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = Client::new(credential, Region::Guangzhou)?;
//!     let resp = client
//!         .generate_random(GenerateRandomRequest::builder().number_of_bytes(16).build())
//!         .await?;
//!     println!("plaintext(base64): {}", resp.plaintext);
//!     Ok(())
//! }
//! ```
//!
//! ## 已封装接口
//!
//! - [`Client::generate_random`]：随机数生成
//! - [`Client::bind_cloud_resource`] / [`Client::unbind_cloud_resource`]：绑定 / 解绑 CMK 与云资源
//! - DataKey：[`Client::import_data_key`]、[`Client::list_data_keys`]、[`Client::list_data_key_detail`]、
//!   [`Client::describe_data_key`]、[`Client::describe_data_keys`]、[`Client::get_data_key_plaintext`]、
//!   [`Client::get_data_key_ciphertext_blob`]、[`Client::enable_data_key`]、[`Client::enable_data_keys`]、
//!   [`Client::disable_data_key`]、[`Client::disable_data_keys`]、[`Client::update_data_key_name`]、
//!   [`Client::update_data_key_description`]、[`Client::schedule_data_key_deletion`]、
//!   [`Client::cancel_data_key_deletion`]
//! - CMK 材料：[`Client::get_parameters_for_import`]、[`Client::import_key_material`]、
//!   [`Client::delete_imported_key_material`]
//! - CMK：[`Client::create_key`]、[`Client::describe_key`]、[`Client::describe_keys`]、
//!   [`Client::list_keys`]、[`Client::list_key_detail`]、[`Client::update_key_description`]、
//!   [`Client::update_alias`]、[`Client::enable_key`]、[`Client::enable_keys`]、
//!   [`Client::disable_key`]、[`Client::disable_keys`]、[`Client::archive_key`]、
//!   [`Client::cancel_key_archive`]、[`Client::schedule_key_deletion`]、[`Client::cancel_key_deletion`]
//! - 轮换：[`Client::enable_key_rotation`]、[`Client::disable_key_rotation`]、
//!   [`Client::get_key_rotation_status`]、[`Client::rotate_key`]
//! - 加解密：[`Client::encrypt`]、[`Client::decrypt`]、[`Client::generate_data_key`]、
//!   [`Client::re_encrypt`]、[`Client::post_quantum_crypto_encrypt`]、
//!   [`Client::post_quantum_crypto_decrypt`]
//! - 非对称：[`Client::sign_by_asymmetric_key`]、[`Client::verify_by_asymmetric_key`]、
//!   [`Client::get_public_key`]、[`Client::asymmetric_sm2_decrypt`]、
//!   [`Client::asymmetric_rsa_decrypt`]、[`Client::post_quantum_crypto_sign`]、
//!   [`Client::post_quantum_crypto_verify`]
//! - 白盒：[`Client::create_white_box_key`]、[`Client::delete_white_box_key`]、
//!   [`Client::enable_white_box_key`]、[`Client::enable_white_box_keys`]、
//!   [`Client::disable_white_box_key`]、[`Client::disable_white_box_keys`]、
//!   [`Client::encrypt_by_white_box`]、[`Client::describe_white_box_key`]、
//!   [`Client::describe_white_box_key_details`]、[`Client::describe_white_box_decrypt_key`]、
//!   [`Client::describe_white_box_service_status`]、
//!   [`Client::overwrite_white_box_device_fingerprints`]、
//!   [`Client::describe_white_box_device_fingerprints`]
//! - 服务：[`Client::create_kms_instance`]、[`Client::get_service_status`]、
//!   [`Client::list_algorithms`]、[`Client::get_regions`]
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`tencent_cloud_common::SdkResult`]：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) | API 层错误（HTTP 200 + `Error` 字段），带 RequestId |
//! | [`SdkError::HttpError`](tencent_cloud_common::SdkError::HttpError) | 网络 / 超时 / 反序列化错误 |
//!
//! 携带 `RequestId` 的错误可直接用于腾讯云工单。

mod api;
mod client;
mod domain;
mod models;
mod types;

pub use client::*;
pub use models::*;
use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// KMS 接口版本，固定值 `"2019-01-18"`。
const API_VERSION: &str = "2019-01-18";

/// 腾讯云 KMS service 名称（用于 TC3 签名）。
const SERVICE_NAME: &str = "kms";

/// 构造一个 kms 服务的 [`SdkRequest`]，自动填充 service/version。
///
/// `region` 由 [`Client::execute`](crate::Client) 在发送前用客户端绑定的 region 注入。
pub(crate) fn new_sdk_request<T: Serialize>(action: &str, payload: T) -> SdkRequest<T> {
    SdkRequest::builder()
        .action(action)
        .service(SERVICE_NAME)
        .version(API_VERSION)
        .payload(payload)
        .build()
}
