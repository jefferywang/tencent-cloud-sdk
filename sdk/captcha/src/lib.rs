//! # 腾讯云验证码（Captcha）Rust SDK
//!
//! 本 crate 提供了腾讯云 [验证码 Captcha](https://cloud.tencent.com/document/product/1110)
//! 服务的 Rust 客户端封装，支持控制台 v1.0/v2.0 接口及服务端票据核查接口。
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_captcha::{CaptchaClient, Credential, DescribeCaptchaAppIdInfoRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = CaptchaClient::new(credential)?;
//!     let req = DescribeCaptchaAppIdInfoRequest::builder()
//!         .captcha_app_id(196783454)
//!         .build();
//!     let resp = client.describe_captcha_appid_info(req).await?;
//!     println!("RequestId: {}, 应用名称: {resp:?}", resp.request_id());
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`CaptchaClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`CaptchaClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`CaptchaClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`CaptchaClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`CaptchaClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`CaptchaClient`]。
//!
//! ## 接口分类
//!
//! ### 控制台 v1.0（应用 / 数据查询）
//! - [`CaptchaClient::describe_captcha_appid_info`]：查询应用 APPID 信息
//! - [`CaptchaClient::update_captcha_app_id_info`]：更新应用 APPID 信息
//! - [`CaptchaClient::describe_captcha_user_all_app_id`]：获取用户全部 AppId
//! - [`CaptchaClient::describe_captcha_data`] / [`CaptchaClient::describe_captcha_data_sum`]：分类查询/统计数据
//! - [`CaptchaClient::describe_captcha_mini_data`] / [`CaptchaClient::describe_captcha_mini_data_sum`]：小程序数据
//! - [`CaptchaClient::describe_captcha_oper_data`] / [`CaptchaClient::describe_captcha_mini_oper_data`]：用户操作数据
//! - [`CaptchaClient::describe_captcha_ticket_data`]：票据数据
//!
//! ### 控制台 v2.0（验证统计）
//! - [`CaptchaClient::get_request_statistics`] / [`CaptchaClient::get_total_request_statistics`]：请求统计
//! - [`CaptchaClient::get_ticket_statistics`] / [`CaptchaClient::get_total_ticket_statistics`]：票据校验统计
//!
//! ### 服务端票据核查
//! - [`CaptchaClient::describe_captcha_result`]：核查验证码票据（Web/APP）
//! - [`CaptchaClient::describe_captcha_rce_result`]：Rce 融合验证核查
//! - [`CaptchaClient::describe_captcha_mini_result`]：核查小程序插件票据
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`SdkResult`]。常见错误：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) | 云 API `Error` 字段，或验证码业务层错误。业务层 `code` 为 `Captcha.<CaptchaCode>`，可用 [`parse_captcha_error_code`] 还原数字码 |
//! | [`SdkError::HttpStatus`](tencent_cloud_common::SdkError::HttpStatus) | 非 2xx HTTP 状态码，且响应无法解析为云 API 错误（含响应体） |
//! | [`SdkError::JsonError`](tencent_cloud_common::SdkError::JsonError) | 请求或响应 JSON 编解码失败；响应侧会尽量带上 `RequestId` |
//! | [`SdkError::HttpError`](tencent_cloud_common::SdkError::HttpError) | 网络 / 超时 / 连接 / 读响应体失败 |
//! | [`SdkError::Unknown`](tencent_cloud_common::SdkError::Unknown) | 响应缺少业务数据 |
//! | [`SdkError::MissingCredential`](tencent_cloud_common::SdkError::MissingCredential) | 签名请求缺少访问凭证 |
//! | [`SdkError::CredentialExpired`](tencent_cloud_common::SdkError::CredentialExpired) | 临时凭证已过期，签名前拒绝继续使用旧密钥 |
//!
//! 创建客户端时，非法接入域名会返回 [`SdkError::InvalidEndpoint`](tencent_cloud_common::SdkError::InvalidEndpoint)。
//! 可用 [`SdkError::request_id`](tencent_cloud_common::SdkError::request_id) 取出已知 `RequestId`，用于腾讯云工单。

#![warn(missing_docs)]

mod api;
mod client;
mod domain;
mod error;
mod models;

pub use client::*;
pub use error::{
    CAPTCHA_ERROR_CODE_PREFIX, captcha_code_from_error, captcha_error_code,
    parse_captcha_error_code,
};
pub use models::*;
/// 重新导出 common 公共类型。这些类型与 [`tencent_cloud_common`] 中的定义是同一类型。
pub use tencent_cloud_common::{
    ClientProfile, Credential, CredentialHandle, HttpClient, HttpProfile, Region, SdkError,
    SdkResponse, SdkResult,
};

/// Captcha 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type CaptchaClient = Client;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reexports_common_types_and_prefixed_client_alias() {
        fn same_credential(credential: Credential) -> tencent_cloud_common::Credential {
            credential
        }
        fn same_region(region: Region) -> tencent_cloud_common::Region {
            region
        }
        fn same_error(error: SdkError) -> tencent_cloud_common::SdkError {
            error
        }

        let _ = same_credential(Credential::new("id", "key"));
        let _ = same_region(Region::Guangzhou);
        let _ = same_error(SdkError::Unknown("x".into()));
        assert_eq!(
            std::any::TypeId::of::<CaptchaClient>(),
            std::any::TypeId::of::<Client>()
        );
        assert_eq!(
            std::any::TypeId::of::<Credential>(),
            std::any::TypeId::of::<tencent_cloud_common::Credential>()
        );
        assert_eq!(
            std::any::TypeId::of::<Region>(),
            std::any::TypeId::of::<tencent_cloud_common::Region>()
        );
        assert_eq!(
            std::any::TypeId::of::<SdkResult<()>>(),
            std::any::TypeId::of::<tencent_cloud_common::SdkResult<()>>()
        );
    }

    /// api.rs 中所有 `new_sdk_request("…")` 的 Action，拼写错误时本表与源码对不上会失败。
    const API_ACTIONS: &[&str] = &[
        "DescribeCaptchaAppIdInfo",
        "DescribeCaptchaData",
        "DescribeCaptchaDataSum",
        "DescribeCaptchaMiniData",
        "DescribeCaptchaMiniDataSum",
        "DescribeCaptchaMiniOperData",
        "DescribeCaptchaOperData",
        "DescribeCaptchaTicketData",
        "DescribeCaptchaUserAllAppId",
        "UpdateCaptchaAppIdInfo",
        "GetRequestStatistics",
        "GetTicketStatistics",
        "GetTotalRequestStatistics",
        "GetTotalTicketStatistics",
        "DescribeCaptchaMiniResult",
        "DescribeCaptchaMiniRiskResult",
        "DescribeCaptchaResult",
        "DescribeCaptchaRceResult",
    ];

    #[test]
    fn new_sdk_request_fills_service_version_action() {
        let req = new_sdk_request(
            "DescribeCaptchaAppIdInfo",
            DescribeCaptchaAppIdInfoRequest::builder()
                .captcha_app_id(196783454)
                .build(),
        );
        assert_eq!(req.action(), "DescribeCaptchaAppIdInfo");
        assert_eq!(req.service(), "captcha");
        assert_eq!(req.version(), "2019-07-22");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
    }

    #[test]
    fn all_api_actions_build_captcha_envelope() {
        assert_eq!(API_ACTIONS.len(), 18);
        for action in API_ACTIONS {
            let req = new_sdk_request(action, serde_json::json!({}));
            assert_eq!(&req.action(), action);
            assert_eq!(req.service(), SERVICE_NAME);
            assert_eq!(req.version(), API_VERSION);
            assert!(req.region().is_none());
        }
    }

    #[test]
    fn api_rs_action_literals_match_registry() {
        let api_src = include_str!("api.rs");
        let mut from_source = Vec::new();
        for line in api_src.lines() {
            let Some(idx) = line.find("new_sdk_request(\"") else {
                continue;
            };
            let rest = &line[idx + "new_sdk_request(\"".len()..];
            let action = rest
                .split('"')
                .next()
                .expect("action string after new_sdk_request(\"");
            from_source.push(action);
        }
        assert_eq!(
            from_source, API_ACTIONS,
            "api.rs Action 字面量与 tests::API_ACTIONS 不一致，请同步更新"
        );
    }

    #[test]
    fn captcha_app_id_keeps_official_json_name() {
        let req = DescribeCaptchaAppIdInfoRequest::builder()
            .captcha_app_id(196783454)
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["CaptchaAppId"], 196783454);
        assert!(body.get("CaptchaAppID").is_none());
    }

    #[test]
    fn captcha_business_error_code_is_namespaced() {
        assert_eq!(captcha_error_code(7), "Captcha.7");
        assert_eq!(parse_captcha_error_code("Captcha.7"), Some(7));
        assert_eq!(
            parse_captcha_error_code("AuthFailure.SignatureFailure"),
            None
        );
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[("models.rs", include_str!("models.rs"))];
        for (name, src) in sources {
            assert_public_models_are_non_exhaustive(src);
            let _ = name;
        }
    }

    fn assert_public_models_are_non_exhaustive(src: &str) {
        let lines: Vec<&str> = src.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            let Some(rest) = trimmed.strip_prefix("pub struct ") else {
                continue;
            };
            let name = rest
                .split([' ', '<', '{', '('])
                .next()
                .expect("struct name");
            let mut found = false;
            let mut j = i;
            while j > 0 {
                j -= 1;
                let attr = lines[j].trim();
                if attr.is_empty() || attr.starts_with("///") || attr.starts_with("#[") {
                    if attr == "#[non_exhaustive]" {
                        found = true;
                        break;
                    }
                    continue;
                }
                break;
            }
            assert!(found, "{name} 缺少 #[non_exhaustive]");
        }
    }
}
