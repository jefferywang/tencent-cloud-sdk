//! # 腾讯云日志服务（CLS）Rust SDK
//!
//! 本 crate 提供了腾讯云 [日志服务](https://cloud.tencent.com/document/product/614)
//! 的 Rust 客户端封装。接口版本固定为 `2020-10-16`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/614/56480>
//!
//! ## Region 设计说明
//!
//! CLS 资源按地域隔离，公共参数 `Region` 为必填：
//!
//! - 创建 [`ClsClient`] 时传入业务 [`Region`]，SDK 会注入每次请求
//! - 默认接入就近域名 `cls.tencentcloudapi.com`（仅非金融区）
//! - 锁定地域节点或访问金融区时使用 [`ClsClient::new_with_region`]
//!
//! 请求结构见：<https://cloud.tencent.com/document/product/614/56473>
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_cls::{ClsClient, Credential, DescribeTopicsRequest, Region};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = ClsClient::new(credential, Region::Guangzhou)?;
//!     let resp = client
//!         .describe_topics(DescribeTopicsRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, total={:?}", resp.request_id(), resp.total_count);
//!     Ok(())
//! }
//! ```
//!
//! ## 上传日志
//!
//! `UploadLog` 的请求体是 protobuf 二进制流，SDK 按官方 `cls.proto` 编码，调用方只需组装日志组：
//!
//! ```no_run
//! # use tencent_cloud_cls::{ClsClient, SdkResult};
//! use tencent_cloud_cls::{Log, LogContent, LogGroup, LogGroupList, UploadLogRequest};
//!
//! # async fn run(client: ClsClient) -> SdkResult<()> {
//! let log = Log::builder()
//!     .time(1_700_000_000_000)
//!     .contents(vec![LogContent::new("level", "info")])
//!     .build();
//! let groups = LogGroupList::new(vec![LogGroup::builder().logs(vec![log]).build()]);
//! client.upload_log(UploadLogRequest::new("topic-id", &groups)).await?;
//! # Ok(())
//! # }
//! ```
//!
//! 需要 `lz4` / `zstd` 压缩时，自行压缩 [`LogGroupList::encode`] 的结果，再用 [`UploadLogRequest::compressed`] 上传。
//!
//! ## AI 对话
//!
//! `ChatCompletions` 使用独立域名 [`AI_ENDPOINT`]，内网环境在构造客户端时设置 `ai_endpoint` 为
//! [`AI_INTERNAL_ENDPOINT`]。[`ClsClient::chat_completions`] 一次返回完整结果，
//! [`ClsClient::chat_completions_stream`] 逐段返回增量内容：
//!
//! ```no_run
//! # use tencent_cloud_cls::{ClsClient, SdkResult};
//! use tencent_cloud_cls::{ChatCompletionsRequest, Message};
//!
//! # async fn run(client: ClsClient) -> SdkResult<()> {
//! let request = ChatCompletionsRequest::builder()
//!     .model("text2sql")
//!     .messages(vec![Message::builder().role("user").content("统计 5xx 日志条数").build()])
//!     .build();
//! let mut stream = client.chat_completions_stream(request).await?;
//! while let Some(chunk) = stream.next_event().await? {
//!     for choice in &chunk.choices {
//!         if let Some(text) = choice.delta.as_ref().and_then(|delta| delta.content.as_deref()) {
//!             print!("{text}");
//!         }
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`ClsClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`ClsClient::credential_handle`] 取出
//!   [`CredentialHandle`]，再交给 [`ClsClient::builder`] 的 `credential_handle(...)`。
//!   随后任意一方 [`ClsClient::set_credential`]，共享方的后续请求都会使用新凭证。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **敏感字段**：密码、密钥、访问令牌等使用 [`secrecy::SecretString`]，`Debug` 不会输出明文。读取明文时调用对应的暴露方法，或 [`secrecy::ExposeSecret::expose_secret`]。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`ClsClient`]。
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/614/56480) 分组拆分到 `api/` 与 `models/`：
//! 日志主题、日志集、索引、机器组、采集配置、日志、指标、告警、仪表盘、数据加工、投递、消费、
//! 数据导入、资源图谱、Agent 可观测等。对外类型与方法仍从 crate 根路径导出。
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
pub use domain::{AI_ENDPOINT, AI_INTERNAL_ENDPOINT};
pub use models::*;
/// 重新导出 common 公共类型。这些类型与 [`tencent_cloud_common`] 中的定义是同一类型。
pub use tencent_cloud_common::{
    ClientProfile, Credential, CredentialHandle, EventStream, HttpClient, HttpProfile, Region,
    SdkError, SdkResponse, SdkResult,
};

/// CLS 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type ClsClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// CLS 接口版本，固定值 `"2020-10-16"`。
pub(crate) const API_VERSION: &str = "2020-10-16";

/// 腾讯云 CLS service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "cls";

/// 构造一个 cls 服务的 [`SdkRequest`]，自动填充 service/version。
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
        assert_eq!(
            std::any::TypeId::of::<ClsClient>(),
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
    }

    #[test]
    fn new_sdk_request_fills_service_version_action() {
        let req = new_sdk_request(
            "DescribeTopics",
            DescribeTopicsRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action(), "DescribeTopics");
        assert_eq!(req.service(), "cls");
        assert_eq!(req.version(), "2020-10-16");
        assert!(req.payload().is_some());
        assert!(!*req.retryable());
    }

    #[test]
    fn describe_topics_response_accepts_missing_null_and_unknown_fields() {
        let missing: DescribeTopicsResponse = serde_json::from_str("{}").unwrap();
        assert_eq!(missing.total_count, None);
        assert!(missing.topics.is_empty());

        let nulls: DescribeTopicsResponse =
            serde_json::from_str(r#"{"TotalCount":null,"Topics":null}"#).unwrap();
        assert_eq!(nulls.total_count, None);
        assert!(nulls.topics.is_empty());

        let extra: DescribeTopicsResponse = serde_json::from_str(
            r#"{"TotalCount":1,"Topics":[{"TopicId":"t-1"}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.total_count, Some(1));
        assert_eq!(extra.topics[0].topic_id.as_deref(), Some("t-1"));
    }

    #[test]
    fn secrets_are_serialized_but_redacted_in_debug() {
        let request = SearchS3RechargeInfoRequest::builder()
            .topic_id("t-1")
            .name("import")
            .bucket("b-1")
            .s3_region("ap-southeast-1")
            .access_key_id("AKIA-test")
            .secret_access_key("S3cret-Value")
            .build();
        assert!(!format!("{request:?}").contains("S3cret-Value"));
        assert_eq!(request.secret_access_key(), "S3cret-Value");
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["SecretAccessKey"], "S3cret-Value");
        assert_eq!(json["S3Region"], "ap-southeast-1");

        let net = NetInfo::builder()
            .host("10.0.0.1")
            .port(8088)
            .token("tok-Value")
            .net_type(2)
            .is_ssl(true)
            .build();
        assert!(!format!("{net:?}").contains("tok-Value"));
        assert_eq!(
            serde_json::to_value(&net).unwrap(),
            serde_json::json!({
                "Host": "10.0.0.1",
                "Port": 8088,
                "Token": "tok-Value",
                "NetType": 2,
                "IsSSL": true
            })
        );

        let created: CreateApiKeyResponse =
            serde_json::from_str(r#"{"ApiKey": "cls_ik_secret"}"#).unwrap();
        assert!(!format!("{created:?}").contains("cls_ik_secret"));
        assert_eq!(created.api_key(), Some("cls_ik_secret"));
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let protocol = KafkaProtocolInfo::builder()
            .ca_certificate_id("ca-1")
            .svr_certificate_id("svr-1")
            .build();
        assert_eq!(
            serde_json::to_value(&protocol).unwrap(),
            serde_json::json!({"CACertificateId": "ca-1", "SVRCertificateId": "svr-1"})
        );

        let network = NetworkInfo::builder()
            .network_type(1)
            .vpc_id("vpc-1")
            .app_id(1u64)
            .build();
        assert_eq!(
            serde_json::to_value(&network).unwrap(),
            serde_json::json!({"NetworkType": 1, "VpcID": "vpc-1", "AppID": 1})
        );

        let filters = EBPFCollectFilters::builder()
            .process_name(EBPFProcessNameFilter::builder().mode(0).build())
            .dest_endpoint(
                EBPFDestEndpointFilter::builder()
                    .mode(1)
                    .endpoints(vec![EBPFEndpoint::builder().ip("10.0.0.1").build()])
                    .build(),
            )
            .dns(EBPFDNSFilter::builder().mode(0).build())
            .build();
        assert_eq!(
            serde_json::to_value(&filters).unwrap(),
            serde_json::json!({
                "ProcessName": {"Mode": 0},
                "DestEndpoint": {"Mode": 1, "Endpoints": [{"IP": "10.0.0.1"}]},
                "DNS": {"Mode": 0}
            })
        );
    }

    #[test]
    fn required_list_marked_nullable_accepts_null() {
        let info: TopicPartitionInfo =
            serde_json::from_str(r#"{"TopicID": null, "Partitions": null}"#).unwrap();
        assert!(info.topic_id.is_empty());
        assert!(info.partitions.is_empty());
    }
}
