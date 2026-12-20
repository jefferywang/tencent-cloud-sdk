//! # 腾讯云短信（SMS）Rust SDK
//!
//! 本 crate 提供了腾讯云 [短信 SMS](https://cloud.tencent.com/document/product/382)
//! 服务的 Rust 客户端封装，覆盖发送短信、模板/签名管理、回执拉取、统计、号码信息查询、
//! 转化率上报等接口。
//!
//! ## Region 设计说明
//!
//! 腾讯云 SMS 所有接口都要求公共参数 `Region`，实现上写入 `X-TC-Region` 请求头，但**短信资源本身不区分地域**。
//! 因此本 SDK 把 region 收敛到客户端：
//!
//! - 创建 [`Client`] 时**强制**传入一个 [`Region`](tencent_cloud_common::Region) 作为
//!   **业务 region**，会自动写入每次请求的 `X-TC-Region`
//! - 默认服务节点 endpoint 使用**就近节点**（`sms.tencentcloudapi.com`，
//!   由腾讯云 DNS 智能解析到延迟最低的集群）
//! - 如需把流量锁定到具体地域节点（金融区合规、专线、灰度等），可使用
//!   [`Client::new_with_region`] 让 endpoint 跟随业务 region
//! - API 方法调用时**无需再传** region
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_common::{Credential, Region};
//! use tencent_cloud_sms::{Client, SendSmsRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = Client::new(credential, Region::Guangzhou)?;
//!
//!     let req = SendSmsRequest::builder()
//!         .phone_number_set(vec!["+8618501234444".to_string()])
//!         .sms_sdk_app_id("1400006666")
//!         .template_id("1110")
//!         .sign_name("腾讯云")
//!         .template_param_set(vec!["4370".to_string()])
//!         .build();
//!
//!     let resp = client.send_sms(req).await?;
//!     println!("RequestId: {}", resp.request_id);
//!     for status in &resp.send_status_set {
//!         println!("{}: {} ({})", status.phone_number, status.code, status.message);
//!     }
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
//! ### 发送短信
//! - [`Client::send_sms`]：发送短信（国内 / 国际港澳台，单次 ≤ 200 个号码）
//! - [`Client::send_multi_global_sms`]：批量发送国际短信（支持不同 SenderId）
//!
//! ### 短信模板
//! - [`Client::add_sms_template`] / [`Client::modify_sms_template`] / [`Client::delete_sms_template`]
//! - [`Client::describe_sms_template_list`]：模板状态查询
//!
//! ### 短信签名
//! - [`Client::add_sms_sign`] / [`Client::modify_sms_sign`] / [`Client::delete_sms_sign`]
//! - [`Client::describe_sms_sign_list`]：签名状态查询
//!
//! ### 状态拉取（需联系腾讯云短信小助手开通）
//! - [`Client::pull_sms_send_status`] / [`Client::pull_sms_send_status_by_phone_number`]：下发状态
//! - [`Client::pull_sms_reply_status`] / [`Client::pull_sms_reply_status_by_phone_number`]：回复状态
//!
//! ### 统计与号码服务
//! - [`Client::send_status_statistics`]：发送数据统计
//! - [`Client::callback_status_statistics`]：回执数据统计
//! - [`Client::sms_packages_statistics`]：套餐包信息统计
//! - [`Client::describe_phone_number_info`]：号码信息查询（单次 ≤ 200 个号码）
//!
//! ### 转化率
//! - [`Client::report_conversion`]：转化率上报（白名单接口）
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`tencent_cloud_common::SdkResult`]。常见错误：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) | 云 API 返回 `Error` 字段，带 `RequestId` |
//! | [`SdkError::HttpStatus`](tencent_cloud_common::SdkError::HttpStatus) | 非 2xx HTTP 状态码，且响应无法解析为云 API 错误（含响应体） |
//! | [`SdkError::JsonError`](tencent_cloud_common::SdkError::JsonError) | 请求或响应 JSON 编解码失败；响应侧会尽量带上 `RequestId` |
//! | [`SdkError::HttpError`](tencent_cloud_common::SdkError::HttpError) | 网络 / 超时 / 连接 / 读响应体失败 |
//! | [`SdkError::Unknown`](tencent_cloud_common::SdkError::Unknown) | 响应缺少业务数据 |
//! | [`SdkError::MissingCredential`](tencent_cloud_common::SdkError::MissingCredential) | 签名请求缺少访问凭证 |
//!
//! 创建客户端时，非法接入域名会返回 [`SdkError::InvalidEndpoint`](tencent_cloud_common::SdkError::InvalidEndpoint)。
//! 可用 [`SdkError::request_id`](tencent_cloud_common::SdkError::request_id) 取出已知 `RequestId`，用于腾讯云工单。
//!
//! **重要**：HTTP 调用成功并不代表每个手机号都发送成功。
//! 调用 [`Client::send_sms`] 后必须遍历返回的 `send_status_set`，逐个检查 `code` 字段
//! 是否等于 `"Ok"`。

mod api;
mod client;
mod domain;
mod models;
mod paginate;

pub use client::*;
pub use models::*;
use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// 短信接口版本，固定值 `"2021-01-11"`。
const API_VERSION: &str = "2021-01-11";

/// 腾讯云短信 service 名称（用于 TC3 签名）。
const SERVICE_NAME: &str = "sms";

/// 构造一个 sms 服务的 [`SdkRequest`]，自动填充 service/version。
///
/// 注意：`region` 不在此处填写，由 [`Client::execute`](crate::Client) 在发送前
/// 用客户端自身绑定的 region 统一注入。
pub(crate) fn new_sdk_request<T: Serialize>(action: &str, payload: T) -> SdkRequest<T> {
    SdkRequest::builder()
        .action(action)
        .service(SERVICE_NAME)
        .version(API_VERSION)
        .payload(payload)
        .build()
}
