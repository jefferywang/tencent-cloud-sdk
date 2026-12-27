//! # 腾讯云云数据库 MySQL（CDB）Rust SDK
//!
//! 本 crate 提供了腾讯云 [云数据库 MySQL](https://cloud.tencent.com/document/product/236)
//! 的 Rust 客户端封装。接口版本固定为 `2017-03-20`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/236/15830>
//!
//! ## Region 设计说明
//!
//! CDB 资源按地域隔离，公共参数 `Region` 为必填：
//!
//! - 创建 [`CdbClient`] 时传入业务 [`Region`]，SDK 会注入每次请求
//! - 默认接入就近域名 `cdb.tencentcloudapi.com`（仅非金融区）
//! - 锁定地域节点或访问金融区时使用 [`CdbClient::new_with_region`]
//!
//! 请求结构见：<https://cloud.tencent.com/document/product/236/15832>
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_cdb::{CdbClient, Credential, DescribeDBInstancesRequest, Region};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = CdbClient::new(credential, Region::Guangzhou)?;
//!     let resp = client
//!         .describe_db_instances(DescribeDBInstancesRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, total={:?}", resp.request_id(), resp.total_count);
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`CdbClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`CdbClient::credential_handle`] 取出
//!   [`CredentialHandle`]，再交给 [`CdbClient::builder`] 的 `credential_handle(...)`。
//!   随后任意一方 [`CdbClient::set_credential`]，共享方的后续请求都会使用新凭证。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **异步任务**：多数变更接口返回 `AsyncRequestId`，用 [`CdbClient::describe_async_request_info`] 查询执行结果。
//! - **幂等重试**：[`CdbClient::create_db_instance`] 与 [`CdbClient::create_db_instance_hour`] 在填写 `ClientToken` 后，
//!   才会对网络失败与 5xx 自动重试。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **敏感字段**：数据库账号密码与备份解密密钥使用 [`secrecy::SecretString`]，`Debug` 不会输出明文。读取明文时调用对应的暴露方法，或 [`secrecy::ExposeSecret::expose_secret`]。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`CdbClient`]。
//!
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/236/15830) 分组拆分到 `api/` 与 `models/`：
//! 实例、数据导入、数据库代理、数据库审计、安全组、任务、数据安全加密、账号、备份、回档、参数、
//! 数据库、监控、日志等。对外类型与方法仍从 crate 根路径导出。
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

/// CDB 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type CdbClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// CDB 接口版本，固定值 `"2017-03-20"`。
pub(crate) const API_VERSION: &str = "2017-03-20";

/// 腾讯云 CDB service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "cdb";

/// 构造一个 cdb 服务的 [`SdkRequest`]，自动填充 service/version。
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
            std::any::TypeId::of::<CdbClient>(),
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
            "DescribeDBInstances",
            DescribeDBInstancesRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action(), "DescribeDBInstances");
        assert_eq!(req.service(), "cdb");
        assert_eq!(req.version(), "2017-03-20");
        assert!(req.payload().is_some());
        assert!(!*req.retryable());
    }

    #[test]
    fn create_db_instance_sets_retryable_when_client_token_present() {
        let builder = || {
            CreateDBInstanceRequest::builder()
                .memory(4000)
                .volume(200)
                .period(1)
                .goods_num(1)
        };
        let without_token =
            new_sdk_request("CreateDBInstance", builder().build()).with_client_token_retry();
        assert!(!*without_token.retryable());

        let with_token = new_sdk_request("CreateDBInstance", builder().client_token("tok").build())
            .with_client_token_retry();
        assert!(*with_token.retryable());
    }

    #[test]
    fn modify_account_password_serializes_secret_but_hides_it_in_debug() {
        let req = ModifyAccountPasswordRequest::builder()
            .instance_id("cdb-test")
            .new_password("Passw0rd_test")
            .accounts(vec![Account::builder().user("root").host("%").build()])
            .build();
        assert!(!format!("{req:?}").contains("Passw0rd_test"));
        assert_eq!(
            serde_json::to_value(&req).unwrap(),
            serde_json::json!({
                "InstanceId": "cdb-test",
                "NewPassword": "Passw0rd_test",
                "Accounts": [{"User": "root", "Host": "%"}]
            })
        );
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let req = CreateBackupRequest::builder()
            .instance_id("cdb-test")
            .backup_method("logical")
            .backup_db_table_list(vec![BackupItem::builder().db("db1").table("tb1").build()])
            .build();
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(
            body["BackupDBTableList"],
            serde_json::json!([{"Db": "db1", "Table": "tb1"}])
        );

        let address: AddressInfo =
            serde_json::from_str(r#"{"Vip": "10.0.0.1", "VPort": 3306}"#).unwrap();
        assert_eq!(address.vport, Some(3306));
    }

    #[test]
    fn describe_db_instances_response_accepts_missing_null_and_unknown_fields() {
        let missing: DescribeDBInstancesResponse = serde_json::from_str("{}").unwrap();
        assert_eq!(missing.total_count, None);
        assert!(missing.items.is_empty());

        let nulls: DescribeDBInstancesResponse =
            serde_json::from_str(r#"{"TotalCount":null,"Items":null}"#).unwrap();
        assert_eq!(nulls.total_count, None);
        assert!(nulls.items.is_empty());

        let extra: DescribeDBInstancesResponse = serde_json::from_str(
            r#"{"TotalCount":1,"Items":[{"InstanceId":"cdb-1"}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.total_count, Some(1));
        assert_eq!(extra.items[0].instance_id.as_deref(), Some("cdb-1"));
    }
}
