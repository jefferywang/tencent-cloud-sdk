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
//! - 创建 [`SmsClient`] 时**强制**传入一个 [`Region`] 作为
//!   **业务 region**，会自动写入每次请求的 `X-TC-Region`
//! - 默认服务节点 endpoint 使用**就近节点**（`sms.tencentcloudapi.com`，
//!   由腾讯云 DNS 智能解析到延迟最低的集群）
//! - 如需把流量锁定到具体地域节点（金融区合规、专线、灰度等），可使用
//!   [`SmsClient::new_with_region`] 让 endpoint 跟随业务 region
//! - API 方法调用时**无需再传** region
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_sms::{SmsClient, Credential, Region, SendSmsRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = SmsClient::new(credential, Region::Guangzhou)?;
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
//!     println!("RequestId: {}", resp.request_id());
//!     for status in &resp.send_status_set {
//!         println!("{}: {} ({})", status.phone_number, status.code, status.message);
//!     }
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`SmsClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`SmsClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`SmsClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`SmsClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`SmsClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`SmsClient`]。
//!
//! ## 接口分类
//!
//! ### 发送短信
//! - [`SmsClient::send_sms`]：发送短信（国内 / 国际港澳台，单次 ≤ 200 个号码）
//! - [`SmsClient::send_multi_global_sms`]：批量发送国际短信（支持不同 SenderId）
//!
//! ### 短信模板
//! - [`SmsClient::add_sms_template`] / [`SmsClient::modify_sms_template`] / [`SmsClient::delete_sms_template`]
//! - [`SmsClient::describe_sms_template_list`]：模板状态查询
//!
//! ### 短信签名
//! - [`SmsClient::add_sms_sign`] / [`SmsClient::modify_sms_sign`] / [`SmsClient::delete_sms_sign`]
//! - [`SmsClient::describe_sms_sign_list`]：签名状态查询
//!
//! ### 状态拉取（需联系腾讯云短信小助手开通）
//! - [`SmsClient::pull_sms_send_status`] / [`SmsClient::pull_sms_send_status_by_phone_number`]：下发状态
//! - [`SmsClient::pull_sms_reply_status`] / [`SmsClient::pull_sms_reply_status_by_phone_number`]：回复状态
//!
//! ### 统计与号码服务
//! - [`SmsClient::send_status_statistics`]：发送数据统计
//! - [`SmsClient::callback_status_statistics`]：回执数据统计
//! - [`SmsClient::sms_packages_statistics`]：套餐包信息统计
//! - [`SmsClient::describe_phone_number_info`]：号码信息查询（单次 ≤ 200 个号码）
//!
//! ### 转化率
//! - [`SmsClient::report_conversion`]：转化率上报（白名单接口）
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`SdkResult`]。常见错误：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`](tencent_cloud_common::SdkError::ApiError) | 云 API 返回 `Error` 字段，带 `RequestId` |
//! | [`SdkError::HttpStatus`](tencent_cloud_common::SdkError::HttpStatus) | 非 2xx HTTP 状态码，且响应无法解析为云 API 错误（含响应体） |
//! | [`SdkError::JsonError`](tencent_cloud_common::SdkError::JsonError) | 请求或响应 JSON 编解码失败；响应侧会尽量带上 `RequestId` |
//! | [`SdkError::HttpError`](tencent_cloud_common::SdkError::HttpError) | 网络 / 超时 / 连接 / 读响应体失败 |
//! | [`SdkError::Unknown`](tencent_cloud_common::SdkError::Unknown) | 响应缺少业务数据 |
//! | [`SdkError::MissingCredential`](tencent_cloud_common::SdkError::MissingCredential) | 签名请求缺少访问凭证 |
//! | [`SdkError::CredentialExpired`](tencent_cloud_common::SdkError::CredentialExpired) | 临时凭证已过期，签名前拒绝继续使用旧密钥 |
//!
//! 创建客户端时，非法接入域名会返回 [`SdkError::InvalidEndpoint`](tencent_cloud_common::SdkError::InvalidEndpoint)。
//! 可用 [`SdkError::request_id`](tencent_cloud_common::SdkError::request_id) 取出已知 `RequestId`，用于腾讯云工单。
//!
//! **重要**：HTTP 调用成功并不代表每个手机号都发送成功。
//! 调用 [`SmsClient::send_sms`] 后必须遍历返回的 `send_status_set`，逐个检查 `code` 字段
//! 是否等于 `"Ok"`。

#![warn(missing_docs)]

mod api;
mod client;
mod domain;
mod models;
mod paginate;

pub use client::*;
pub use models::*;
/// 重新导出 common 公共类型。这些类型与 [`tencent_cloud_common`] 中的定义是同一类型。
pub use tencent_cloud_common::{
    ClientProfile, Credential, CredentialHandle, HttpClient, HttpProfile, Region, SdkError,
    SdkResponse, SdkResult,
};

/// SMS 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type SmsClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// 短信接口版本，固定值 `"2021-01-11"`。
const API_VERSION: &str = "2021-01-11";

/// 腾讯云短信 service 名称（用于 TC3 签名）。
const SERVICE_NAME: &str = "sms";

/// 构造一个 sms 服务的 [`SdkRequest`]，自动填充 service/version。
///
/// 注意：`region` 不在此处填写，由 [`SmsClient::execute`](crate::SmsClient) 在发送前
/// 用客户端自身绑定的 region 统一注入。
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
    use tencent_cloud_common::Region;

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
            std::any::TypeId::of::<SmsClient>(),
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

    #[test]
    fn new_sdk_request_fills_service_version_action() {
        let req = new_sdk_request(
            "SendSms",
            SendSmsRequest::builder()
                .phone_number_set(vec!["+8618501234444".to_string()])
                .sms_sdk_app_id("1400006666")
                .template_id("1110")
                .build(),
        );
        assert_eq!(req.action(), "SendSms");
        assert_eq!(req.service(), "sms");
        assert_eq!(req.version(), "2021-01-11");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
    }

    #[test]
    fn send_sms_request_matches_official_sample_shape() {
        let req = SendSmsRequest::builder()
            .phone_number_set(vec!["+8618501234444".to_string()])
            .sms_sdk_app_id("1400006666")
            .sign_name("腾讯云")
            .template_id("1110")
            .template_param_set(vec!["4370".to_string()])
            .build();
        let envelope = new_sdk_request("SendSms", req);
        let body = serde_json::to_value(envelope.payload().as_ref().unwrap()).unwrap();
        assert_eq!(
            body["PhoneNumberSet"],
            serde_json::json!(["+8618501234444"])
        );
        assert_eq!(body["SmsSdkAppId"], "1400006666");
        assert_eq!(body["SignName"], "腾讯云");
        assert_eq!(body["TemplateId"], "1110");
        assert_eq!(body["TemplateParamSet"], serde_json::json!(["4370"]));
        assert!(body.get("SenderId").is_none());
        assert!(body.get("ExtendCode").is_none());
    }

    #[test]
    fn send_sms_response_treats_missing_lists_as_empty() {
        let missing: SendSmsResponse = serde_json::from_str("{}").unwrap();
        assert!(missing.send_status_set.is_empty());

        let extra: SendSmsResponse = serde_json::from_str(
            r#"{"SendStatusSet":[{"SerialNo":"s1","PhoneNumber":"+8618501234444","Fee":1,"Code":"Ok","Message":"send success","IsoCode":"CN"}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.send_status_set.len(), 1);
        assert_eq!(extra.send_status_set[0].code, "Ok");
        assert_eq!(extra.send_status_set[0].phone_number, "+8618501234444");
    }

    #[test]
    fn describe_sms_template_list_response_treats_missing_list_as_empty() {
        let missing: DescribeSmsTemplateListResponse = serde_json::from_str("{}").unwrap();
        assert!(missing.describe_template_status_set.is_empty());

        let extra: DescribeSmsTemplateListResponse = serde_json::from_str(
            r#"{"DescribeTemplateStatusSet":[{"TemplateName":"验证码","TemplateId":1110,"StatusCode":0}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.describe_template_status_set.len(), 1);
        assert_eq!(extra.describe_template_status_set[0].template_id, 1110);
        assert_eq!(
            extra.describe_template_status_set[0].template_name,
            "验证码"
        );
    }

    #[test]
    fn describe_sms_template_list_pages_keeps_request_pagination() {
        let client = Client::new(
            tencent_cloud_common::Credential::new("id", "key"),
            Region::Guangzhou,
        )
        .unwrap();
        let request = DescribeSmsTemplateListRequest::builder()
            .international(0)
            .limit(20u64)
            .build();
        let _pages = client.describe_sms_template_list_pages(request);
    }

    /// api.rs 中所有 `new_sdk_request("…")` 的 Action，拼写错误时本表与源码对不上会失败。
    const API_ACTIONS: &[&str] = &[
        "CallbackStatusStatistics",
        "SendStatusStatistics",
        "SmsPackagesStatistics",
        "AddSmsTemplate",
        "DeleteSmsTemplate",
        "DescribeSmsTemplateList",
        "ModifySmsTemplate",
        "AddSmsSign",
        "DeleteSmsSign",
        "DescribeSmsSignList",
        "ModifySmsSign",
        "PullSmsReplyStatus",
        "PullSmsReplyStatusByPhoneNumber",
        "PullSmsSendStatus",
        "PullSmsSendStatusByPhoneNumber",
        "DescribePhoneNumberInfo",
        "ReportConversion",
        "SendSms",
        "SendMultiGlobalSms",
    ];

    #[test]
    fn all_api_actions_build_sms_envelope() {
        assert_eq!(API_ACTIONS.len(), 19);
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
    fn describe_sms_template_list_pagination_uses_official_fields() {
        use tencent_cloud_common::{OffsetLimitPage, OffsetLimitRequest};

        let mut req = DescribeSmsTemplateListRequest::builder()
            .international(0)
            .offset(10u64)
            .limit(20u64)
            .build();
        assert_eq!(req.pagination_offset(), 10);
        assert_eq!(req.pagination_limit(), Some(20));
        req.set_pagination_offset(30);
        req.set_pagination_limit(40);
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["Offset"], 30);
        assert_eq!(body["Limit"], 40);
        assert_eq!(body["International"], 0);

        let resp: DescribeSmsTemplateListResponse = serde_json::from_str(
            r#"{"DescribeTemplateStatusSet":[{"TemplateName":"验证码","TemplateId":1110,"StatusCode":0}]}"#,
        )
        .unwrap();
        assert_eq!(resp.page_total_count(), None);
        assert_eq!(resp.page_item_count(), 1);
        assert_eq!(resp.describe_template_status_set[0].template_id, 1110);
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
