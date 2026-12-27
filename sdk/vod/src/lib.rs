//! # 腾讯云云点播（VOD）Rust SDK
//!
//! 本 crate 提供了腾讯云 [云点播 VOD](https://cloud.tencent.com/document/product/266)
//! 的 Rust 客户端封装。接口版本固定为 `2018-07-17`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/266/31753>
//!
//! ## Region 设计说明
//!
//! 云点播多数接口的公共参数 `Region` 为可选；`ApplyUpload`、`CommitUpload` 等接口文档将 `Region` 标为必填。因此：
//!
//! - [`VodClient::new`] 默认就近接入 `vod.tencentcloudapi.com`，不强制注入 Region
//! - 需要锁定地域节点，或调用文档要求 Region 的接口时，使用 [`VodClient::new_with_region`]
//! - 自定义接入域名时使用 [`VodClient::new_with_endpoint`]
//!
//! 请求结构见：<https://cloud.tencent.com/document/product/266/31755>
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_vod::{VodClient, Credential, DescribeMediaInfosRequest};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = VodClient::new(credential)?;
//!     let resp = client
//!         .describe_media_infos(
//!             DescribeMediaInfosRequest::builder()
//!                 .file_ids(vec!["5285485487985271487".to_string()])
//!                 .build(),
//!         )
//!         .await?;
//!     println!("RequestId: {}, media={}", resp.request_id(), resp.media_info_set.len());
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`VodClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`VodClient::credential_handle`] 取出
//!   [`CredentialHandle`]，再交给 [`VodClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`VodClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`VodClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **敏感字段**：临时上传凭证中的 `SecretId`、`SecretKey`、`Token` 使用 [`secrecy::SecretString`]，`Debug` 不会输出明文。读取明文时调用对应结构体上的暴露方法，或 [`secrecy::ExposeSecret::expose_secret`]。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`VodClient`]。
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/266/31753) 分组拆分到 `api/` 与 `models/`：
//! AI 创作、媒体处理、图片处理、参数模板、任务流、任务管理、媒体上传、媒体管理、事件通知、
//! 媒体分类、域名管理、分发、AI 样本、园区、数据统计、轮播、实时日志、其他接口与废弃接口。
//! 对外类型与方法仍从 crate 根路径导出。
//!
//! ## 错误处理
//!
//! 所有 API 返回 [`SdkResult`]。常见错误：
//!
//! | 错误变体 | 触发场景 |
//! |---|---|
//! | [`SdkError::ApiError`] | 云 API 返回 `Error` 字段，带 `RequestId` |
//! | [`SdkError::HttpStatus`] | 非 2xx HTTP 状态码，且响应无法解析为云 API 错误（含响应体） |
//! | [`SdkError::JsonError`] | 请求或响应 JSON 编解码失败；响应侧会尽量带上 `RequestId` |
//! | [`SdkError::HttpError`] | 网络 / 超时 / 连接 / 读响应体失败 |
//! | [`SdkError::Unknown`] | 响应缺少业务数据 |
//! | [`SdkError::MissingCredential`] | 签名请求缺少访问凭证 |
//! | [`SdkError::CredentialExpired`] | 临时凭证已过期，签名前拒绝继续使用旧密钥 |
//!
//! 创建客户端时，非法接入域名会返回 [`SdkError::InvalidEndpoint`]。
//! 可用 [`SdkError::request_id`] 取出已知 `RequestId`，用于腾讯云工单。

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

/// 云点播客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type VodClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// 云点播接口版本，固定值 `"2018-07-17"`。
pub(crate) const API_VERSION: &str = "2018-07-17";

/// 腾讯云点播 service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "vod";

/// 构造一个 vod 服务的 [`SdkRequest`]，自动填充 service/version。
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
            std::any::TypeId::of::<VodClient>(),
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
            "DescribeMediaInfos",
            DescribeMediaInfosRequest::builder()
                .file_ids(vec!["5285485487985271487".to_string()])
                .build(),
        );
        assert_eq!(req.action(), "DescribeMediaInfos");
        assert_eq!(req.service(), "vod");
        assert_eq!(req.version(), "2018-07-17");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "ApplyUpload",
            ApplyUploadRequest::builder().media_type("mp4").build(),
        );
        assert!(req.region().is_none());
        client::bind_request_region(&mut req, &Region::Guangzhou);
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn apply_upload_request_required_fields_serialize() {
        let req = ApplyUploadRequest::builder()
            .media_type("mp4")
            .sub_app_id(123456u64)
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["MediaType"], "mp4");
        assert_eq!(body["SubAppId"], 123456);
        assert!(body.get("CoverType").is_none());
    }

    #[test]
    fn describe_media_infos_response_treats_missing_and_null_lists_as_empty() {
        let missing: DescribeMediaInfosResponse = serde_json::from_str("{}").unwrap();
        assert!(missing.media_info_set.is_empty());
        assert!(missing.not_exist_file_id_set.is_empty());

        let nulls: DescribeMediaInfosResponse =
            serde_json::from_str(r#"{"MediaInfoSet":null,"NotExistFileIdSet":null}"#).unwrap();
        assert!(nulls.media_info_set.is_empty());
        assert!(nulls.not_exist_file_id_set.is_empty());
    }

    #[test]
    fn describe_task_detail_deserializes_process_media_by_mps_task() {
        let resp: DescribeTaskDetailResponse = serde_json::from_str(
            r#"{"TaskType":"ProcessMediaByMPS","ProcessMediaByMPSTask":{"TaskId":"t1"}}"#,
        )
        .unwrap();
        assert_eq!(
            resp.process_media_by_mps_task
                .as_ref()
                .and_then(|t| t.task_id.as_deref()),
            Some("t1")
        );
    }

    #[test]
    fn event_content_deserializes_process_media_by_mps_complete_event() {
        let event: EventContent = serde_json::from_str(
            r#"{"EventType":"ProcessMediaByMPSComplete","ProcessMediaByMPSCompleteEvent":{"TaskId":"t2"}}"#,
        )
        .unwrap();
        assert_eq!(
            event
                .process_media_by_mps_complete_event
                .as_ref()
                .and_then(|t| t.task_id.as_deref()),
            Some("t2")
        );
    }
}
