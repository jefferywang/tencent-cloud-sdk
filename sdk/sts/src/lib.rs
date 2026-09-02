//! # 腾讯云安全凭证服务（STS）Rust SDK
//!
//! 本 crate 提供了腾讯云 [安全凭证服务 STS](https://cloud.tencent.com/document/product/1312)
//! 的 Rust 客户端封装，覆盖身份信息查询、API 密钥拉取、以及各类临时访问凭证的申请接口。
//!
//! ## Region 设计说明
//!
//! 腾讯云 STS 所有接口都要求请求体携带 `Region` 字段，但**凭证服务资源本身不区分地域**。
//! 因此本 SDK 把 region 收敛到客户端：
//!
//! - 创建 [`Client`] 时**强制**传入一个 [`Region`](tencent_cloud_common::Region) 作为
//!   **业务 region**，会自动注入到每次 API 请求体里
//! - 默认服务节点 endpoint 使用**就近节点**（`sts.tencentcloudapi.com`，
//!   由腾讯云 DNS 智能解析到延迟最低的集群）
//! - 如需把流量锁定到具体地域节点（金融区合规、专线、灰度等），可使用
//!   [`Client::new_with_local_endpoint`] 让 endpoint 跟随业务 region
//! - API 方法调用时**无需再传** region
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_common::{Credential, Region};
//! use tencent_cloud_sts::Client;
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
//!     let resp = client.get_caller_identity().await?;
//!     println!("ARN: {}, AccountId: {}", resp.arn, resp.account_id);
//!     Ok(())
//! }
//! ```
//!
//! ## 接口分类
//!
//! ### 身份信息
//! - [`Client::get_caller_identity`]：获取当前调用者的身份信息
//! - [`Client::query_api_key`]：拉取 API 密钥列表
//!
//! ### 临时访问凭证
//! - [`Client::get_federation_token`]：获取联合身份临时访问凭证
//! - [`Client::get_session_token`]：获取 MFA 临时证书
//!
//! ### 扮演角色
//! - [`Client::assume_role`]：申请扮演角色临时访问凭证
//! - [`Client::assume_role_with_saml`]：根据 SAML 断言申请角色临时访问凭证
//! - [`Client::assume_role_with_web_identity`]：申请 OIDC 角色临时访问凭证
//!
//! ## 联合身份接口的特殊签名方式
//!
//! [`Client::assume_role_with_saml`] 与 [`Client::assume_role_with_web_identity`] 属于
//! **联合身份（SSO）**接口，其鉴权不依赖腾讯云长期密钥，而是通过请求体里的 SAML 断言 /
//! OIDC 令牌完成。因此这两个接口发送请求时会使用 `Authorization: SKIP` 跳过标准 TC3 签名，
//! 且**不会**携带 `X-TC-Token`（文档要求，详见
//! [根据 SAML 断言申请角色临时访问凭证](https://cloud.tencent.com/document/product/1312/48196)）。
//!
//! 注意：由于客户端仍需传入 [`Credential`](tencent_cloud_common::Credential) 才能构造，
//! 对于这两个接口，`Credential` 的 `secret_key` 不会被用于签名，可填入任意占位值。
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`tencent_cloud_common::SdkResult`]，可能的错误：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) | API 层错误（HTTP 200 + `Error` 字段），带 `RequestId` |
//! | [`SdkError::HttpError`](tencent_cloud_common::SdkError::HttpError) | 网络 / 超时 / 反序列化错误 |
//!
//! 所有携带 `RequestId` 的错误可直接用于腾讯云客服支持工单。

mod api;
mod client;
mod domain;
mod models;

pub use client::*;
pub use models::*;
use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// 安全凭证服务接口版本，固定值 `2018-08-13`。
const API_VERSION: &str = "2018-08-13";

/// 安全凭证服务 service 名称（用于 TC3 签名）。
const SERVICE_NAME: &str = "sts";

/// 构造一个 sts 服务的 [`SdkRequest`]，自动填充 service/version。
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
