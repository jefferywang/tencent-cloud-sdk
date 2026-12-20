//! # 腾讯云云服务器（CVM）Rust SDK
//!
//! 本 crate 提供了腾讯云 [云服务器 CVM](https://cloud.tencent.com/document/product/213)
//! 的 Rust 客户端封装。接口版本固定为 `2017-03-12`，走云 API 3.0（TC3）。
//!
//! 接口清单见：<https://cloud.tencent.com/document/product/213/15689>
//!
//! ## Region 设计说明
//!
//! CVM 资源按地域隔离，公共参数 `Region` 为必填：
//!
//! - 创建 [`Client`] 时传入业务 [`Region`](tencent_cloud_common::Region)，SDK 会注入每次请求
//! - 默认接入就近域名 `cvm.tencentcloudapi.com`（仅非金融区）
//! - 锁定地域节点或访问金融区时使用 [`Client::new_with_region`]
//!
//! 请求结构见：<https://cloud.tencent.com/document/product/213/15691>
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_common::{Credential, Region};
//! use tencent_cloud_cvm::{Client, DescribeInstancesRequest};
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
//!         .describe_instances(DescribeInstancesRequest::builder().limit(20u64).build())
//!         .await?;
//!     println!("RequestId: {}, total={}", resp.request_id, resp.total_count);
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
//! ## 接口分类（与官方概览一致）
//!
//! 源码按 [API 概览](https://cloud.tencent.com/document/product/213/15689) 分组拆分到 `api/` 与 `models/`：
//! 地域、实例、专用宿主机（CDH）、云托付物理服务器（CHC）、置放群组、镜像、密钥、安全组、
//! 网络、实例启动模板、维修任务、高性能计算集群等。
//! 对外类型与方法仍从 crate 根路径导出。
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

mod api;
mod client;
mod domain;
mod models;
mod paginate;

pub use client::*;
pub use models::*;
use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// CVM 接口版本，固定值 `"2017-03-12"`。
pub(crate) const API_VERSION: &str = "2017-03-12";

/// 腾讯云 CVM service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "cvm";

/// 构造一个 cvm 服务的 [`SdkRequest`]，自动填充 service/version。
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
    fn new_sdk_request_fills_service_version_action() {
        let req = new_sdk_request(
            "DescribeInstances",
            DescribeInstancesRequest::builder().limit(20u64).build(),
        );
        assert_eq!(req.action, "DescribeInstances");
        assert_eq!(req.service, "cvm");
        assert_eq!(req.version, "2017-03-12");
        assert!(req.region.is_none());
        assert!(req.payload.is_some());
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "StartInstances",
            StartInstancesRequest::builder()
                .instance_ids(vec!["ins-xxxxxxxx".into()])
                .build(),
        );
        assert!(req.region.is_none());
        client::bind_request_region(&mut req, &Region::Guangzhou);
        assert_eq!(
            req.region.as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn start_instances_request_required_fields_serialize() {
        let req = StartInstancesRequest::builder()
            .instance_ids(vec!["ins-a".into(), "ins-b".into()])
            .build();
        let envelope = new_sdk_request("StartInstances", req);
        let body = serde_json::to_value(envelope.payload.as_ref().unwrap()).unwrap();
        assert_eq!(body["InstanceIds"], serde_json::json!(["ins-a", "ins-b"]));
    }

    #[test]
    fn describe_instances_response_treats_missing_and_null_lists_as_empty() {
        let missing: DescribeInstancesResponse = serde_json::from_str("{}").unwrap();
        assert_eq!(missing.total_count, 0);
        assert!(missing.instance_set.is_empty());

        let nulls: DescribeInstancesResponse =
            serde_json::from_str(r#"{"TotalCount":null,"InstanceSet":null}"#).unwrap();
        assert_eq!(nulls.total_count, 0);
        assert!(nulls.instance_set.is_empty());

        let extra: DescribeInstancesResponse = serde_json::from_str(
            r#"{"TotalCount":1,"InstanceSet":[{"InstanceId":"ins-1"}],"FutureField":true}"#,
        )
        .unwrap();
        assert_eq!(extra.total_count, 1);
        assert_eq!(extra.instance_set[0].instance_id.as_deref(), Some("ins-1"));
    }

    #[test]
    fn describe_instances_pages_keeps_request_pagination() {
        let client = Client::new(
            tencent_cloud_common::Credential::new("id", "key"),
            tencent_cloud_common::Region::Guangzhou,
        )
        .unwrap();
        let request = DescribeInstancesRequest::builder().limit(20u64).build();
        let _pages = client.describe_instances_pages(request);
    }

    #[test]
    fn nested_filter_and_data_disk_support_builder() {
        let filter = Filter::builder()
            .name("zone")
            .values(vec!["ap-guangzhou-6".to_string()])
            .build();
        assert_eq!(filter.name.as_deref(), Some("zone"));
        assert_eq!(
            filter.values.as_deref(),
            Some(["ap-guangzhou-6".to_string()].as_slice())
        );

        let disk = DataDisk::builder()
            .disk_size(50)
            .disk_type("CLOUD_PREMIUM")
            .build();
        assert_eq!(disk.disk_size, Some(50));
        assert_eq!(disk.disk_type.as_deref(), Some("CLOUD_PREMIUM"));
    }

    #[test]
    fn acronym_fields_keep_official_json_names() {
        let accessible = InternetAccessible::builder()
            .ipv4_address_type("WanIP")
            .ipv6_address_type("EIPv6")
            .anti_ddos_package_id("bgp-xxxxx")
            .build();
        let body = serde_json::to_value(&accessible).unwrap();
        assert_eq!(body["IPv4AddressType"], "WanIP");
        assert_eq!(body["IPv6AddressType"], "EIPv6");
        assert_eq!(body["AntiDDoSPackageId"], "bgp-xxxxx");
        assert!(body.get("Ipv4AddressType").is_none());
        assert!(body.get("AntiDdosPackageId").is_none());

        let instance: Instance = serde_json::from_str(
            r#"{"IPv6Addresses":["2402:4e00::1"],"PublicIPv6Addresses":["2402:4e00::2"]}"#,
        )
        .unwrap();
        assert_eq!(instance.ipv6_addresses, vec!["2402:4e00::1".to_string()]);
        assert_eq!(
            instance.public_ipv6_addresses,
            vec!["2402:4e00::2".to_string()]
        );
    }
}
