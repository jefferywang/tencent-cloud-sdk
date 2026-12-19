//! # 腾讯云验证码（Captcha）Rust SDK
//!
//! 本 crate 提供了腾讯云 [验证码 Captcha](https://cloud.tencent.com/document/product/1110)
//! 服务的 Rust 客户端封装，支持控制台 v1.0/v2.0 接口及服务端票据核查接口。
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_captcha::{Client, DescribeCaptchaAppIdInfoRequest};
//! use tencent_cloud_common::Credential;
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = Client::new(credential)?;
//!     let req = DescribeCaptchaAppIdInfoRequest::builder()
//!         .captcha_app_id(196783454)
//!         .build();
//!     let resp = client.describe_captcha_appid_info(req).await?;
//!     println!("RequestId: {}, 应用名称: {resp:?}", resp.request_id);
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`Client::builder`] 自定义 `endpoint`、注入自定义 `reqwest::Client`、配置重试/代理（`ClientProfile`）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`Client::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`Client::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`Client::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`Client`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`；如需切换原生 TLS，请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//!
//! ## 接口分类
//!
//! ### 控制台 v1.0（应用 / 数据查询）
//! - [`Client::describe_captcha_appid_info`]：查询应用 APPID 信息
//! - [`Client::update_captcha_app_id_info`]：更新应用 APPID 信息
//! - [`Client::describe_captcha_user_all_app_id`]：获取用户全部 AppId
//! - [`Client::describe_captcha_data`] / [`Client::describe_captcha_data_sum`]：分类查询/统计数据
//! - [`Client::describe_captcha_mini_data`] / [`Client::describe_captcha_mini_data_sum`]：小程序数据
//! - [`Client::describe_captcha_oper_data`] / [`Client::describe_captcha_mini_oper_data`]：用户操作数据
//! - [`Client::describe_captcha_ticket_data`]：票据数据
//!
//! ### 控制台 v2.0（验证统计）
//! - [`Client::get_request_statistics`] / [`Client::get_total_request_statistics`]：请求统计
//! - [`Client::get_ticket_statistics`] / [`Client::get_total_ticket_statistics`]：票据校验统计
//!
//! ### 服务端票据核查
//! - [`Client::describe_captcha_result`]：核查验证码票据（Web/APP）
//! - [`Client::describe_captcha_rce_result`]：Rce 融合验证核查
//! - [`Client::describe_captcha_mini_result`]：核查小程序插件票据
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`SdkResult`](tencent_cloud_common::SdkResult)，包含两类错误：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) | 云 API `Error` 字段或验证码业务层错误（`CaptchaCode != 0` && `CaptchaCode != 1`），带 RequestId |
//! | [`SdkError::HttpStatus`](tencent_cloud_common::SdkError::HttpStatus) | 非 2xx HTTP 状态码（含响应体） |
//! | [`SdkError::HttpError`](tencent_cloud_common::SdkError::HttpError) | 网络 / 超时 / 连接错误 |
//!
//! 所有携带 `RequestId` 的错误都可直接用于腾讯云客服支持工单。

mod api;
mod client;
mod domain;
mod models;

pub use client::*;
pub use models::*;
use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// 验证码接口版本，固定值 `"2019-07-22"`。
const API_VERSION: &str = "2019-07-22";

/// 腾讯云验证码 service 名称（用于 TC3 签名）。
const SERVICE_NAME: &str = "captcha";

/// 构造一个 captcha 服务的 [`SdkRequest`]，自动填充 service/version。
pub(crate) fn new_sdk_request<T: Serialize>(action: &str, payload: T) -> SdkRequest<T> {
    SdkRequest::builder()
        .action(action)
        .service(SERVICE_NAME)
        .version(API_VERSION)
        .payload(payload)
        .build()
}
