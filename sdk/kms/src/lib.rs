//! # 腾讯云密钥管理系统（KMS）Rust SDK
//!
//! 本 crate 提供了腾讯云 [密钥管理系统 KMS](https://cloud.tencent.com/document/product/573)
//! 的 Rust 客户端封装。接口版本固定为 `2019-01-18`，走云 API 3.0（TC3）。
//!
//! ## Region 设计说明
//!
//! KMS 主密钥按地域隔离，公共参数 `Region` 为必填：
//!
//! - 创建 [`KmsClient`] 时传入业务 [`Region`]，SDK 会注入每次请求
//! - 默认接入就近域名 `kms.tencentcloudapi.com`（仅非金融区）
//! - 锁定地域节点或访问金融区时使用 [`KmsClient::new_with_region`]
//!
//! 请求结构见：<https://cloud.tencent.com/document/product/573/34405>
//!
//! ## 快速开始
//!
//! ```no_run
//! use anyhow::Result;
//! use tencent_cloud_kms::{KmsClient, Credential, GenerateRandomRequest, Region};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let credential = Credential::builder()
//!         .secret_id("AKIDxxxxxxxxxxxxxxxx")
//!         .secret_key("xxxxxxxxxxxxxxxx")
//!         .build();
//!
//!     let client = KmsClient::new(credential, Region::Guangzhou)?;
//!     let resp = client
//!         .generate_random(GenerateRandomRequest::builder().number_of_bytes(16).build())
//!         .await?;
//!     println!("RequestId: {}, plaintext_len={}", resp.request_id(), resp.plaintext_bytes()?.len());
//!     Ok(())
//! }
//! ```
//!
//! ## 进阶用法
//!
//! - **自定义构造**：通过 [`KmsClient::builder`] 自定义 `endpoint`、注入自定义 [`HttpClient`]、配置 [`ClientProfile`] / [`HttpProfile`]（含 `backup_endpoint`、`apigw_endpoint`、重试与代理）。
//! - **凭证热更新**：[`Clone`] 后共享同一凭证槽。跨客户端共享时，用 [`KmsClient::credential_handle`] 取出
//!   [`CredentialHandle`](tencent_cloud_common::CredentialHandle)，再交给 [`KmsClient::builder`] 的
//!   `credential_handle(...)`。随后任意一方 [`KmsClient::set_credential`]，共享方的后续请求都会使用新凭证。
//!   详见 [`KmsClient`] 的凭证热更新说明。
//! - **响应元数据**：所有接口返回 `SdkResponse<T>`，可通过 `resp.request_id()` 获取腾讯云 `RequestId`。
//! - **TLS 切换**：默认启用 `rustls`。`native-tls` 与 `rustls` 互斥；切换时请使用 `default-features = false, features = ["native-tls"]`。
//! - **可选 tracing**：启用 feature `tracing` 后，在 Cloud API 请求发送链路输出脱敏后的 span 与事件。
//! - **模型演进**：请求、响应及嵌套模型标了 `#[non_exhaustive]`。请用 `Builder` 或 `Default` 构造；后续官方 API 新增字段时，下游不必改结构体字面量。
//! - **公共类型**：[`Credential`]、[`Region`]、[`SdkError`] 等由本 crate 重新导出，与 [`tencent_cloud_common`] 中的定义是同一类型。推荐使用 [`KmsClient`]。
//!
//! ## 已封装接口
//!
//! - [`KmsClient::generate_random`]：随机数生成
//! - [`KmsClient::bind_cloud_resource`] / [`KmsClient::unbind_cloud_resource`]：绑定 / 解绑 CMK 与云资源
//! - DataKey：[`KmsClient::import_data_key`]、[`KmsClient::list_data_keys`]、[`KmsClient::list_data_key_detail`]、
//!   [`KmsClient::describe_data_key`]、[`KmsClient::describe_data_keys`]、[`KmsClient::get_data_key_plaintext`]、
//!   [`KmsClient::get_data_key_ciphertext_blob`]、[`KmsClient::enable_data_key`]、[`KmsClient::enable_data_keys`]、
//!   [`KmsClient::disable_data_key`]、[`KmsClient::disable_data_keys`]、[`KmsClient::update_data_key_name`]、
//!   [`KmsClient::update_data_key_description`]、[`KmsClient::schedule_data_key_deletion`]、
//!   [`KmsClient::cancel_data_key_deletion`]
//! - CMK 材料：[`KmsClient::get_parameters_for_import`]、[`KmsClient::import_key_material`]、
//!   [`KmsClient::delete_imported_key_material`]
//! - CMK：[`KmsClient::create_key`]、[`KmsClient::describe_key`]、[`KmsClient::describe_keys`]、
//!   [`KmsClient::list_keys`]、[`KmsClient::list_key_detail`]、[`KmsClient::update_key_description`]、
//!   [`KmsClient::update_alias`]、[`KmsClient::enable_key`]、[`KmsClient::enable_keys`]、
//!   [`KmsClient::disable_key`]、[`KmsClient::disable_keys`]、[`KmsClient::archive_key`]、
//!   [`KmsClient::cancel_key_archive`]、[`KmsClient::schedule_key_deletion`]、[`KmsClient::cancel_key_deletion`]
//! - 轮换：[`KmsClient::enable_key_rotation`]、[`KmsClient::disable_key_rotation`]、
//!   [`KmsClient::get_key_rotation_status`]、[`KmsClient::rotate_key`]
//! - 加解密：[`KmsClient::encrypt`]、[`KmsClient::decrypt`]、[`KmsClient::generate_data_key`]、
//!   [`KmsClient::re_encrypt`]、[`KmsClient::post_quantum_crypto_encrypt`]、
//!   [`KmsClient::post_quantum_crypto_decrypt`]
//! - 非对称：[`KmsClient::sign_by_asymmetric_key`]、[`KmsClient::verify_by_asymmetric_key`]、
//!   [`KmsClient::get_public_key`]、[`KmsClient::asymmetric_sm2_decrypt`]、
//!   [`KmsClient::asymmetric_rsa_decrypt`]、[`KmsClient::post_quantum_crypto_sign`]、
//!   [`KmsClient::post_quantum_crypto_verify`]
//! - 白盒：[`KmsClient::create_white_box_key`]、[`KmsClient::delete_white_box_key`]、
//!   [`KmsClient::enable_white_box_key`]、[`KmsClient::enable_white_box_keys`]、
//!   [`KmsClient::disable_white_box_key`]、[`KmsClient::disable_white_box_keys`]、
//!   [`KmsClient::encrypt_by_white_box`]、[`KmsClient::describe_white_box_key`]、
//!   [`KmsClient::describe_white_box_key_details`]、[`KmsClient::describe_white_box_decrypt_key`]、
//!   [`KmsClient::describe_white_box_service_status`]、
//!   [`KmsClient::overwrite_white_box_device_fingerprints`]、
//!   [`KmsClient::describe_white_box_device_fingerprints`]
//! - 服务：[`KmsClient::create_kms_instance`]、[`KmsClient::get_service_status`]、
//!   [`KmsClient::list_algorithms`]、[`KmsClient::get_regions`]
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
//! | [`SdkError::InvalidParameter`](tencent_cloud_common::SdkError::InvalidParameter) | 本地参数校验失败，请求未发往服务端 |
//!
//! 创建客户端时，非法接入域名会返回 [`SdkError::InvalidEndpoint`](tencent_cloud_common::SdkError::InvalidEndpoint)。
//! 可用 [`SdkError::request_id`](tencent_cloud_common::SdkError::request_id) 取出已知 `RequestId`，用于腾讯云工单。

#![warn(missing_docs)]

mod api;
mod client;
mod codec;
mod domain;
mod models;
mod paginate;
mod types;
mod util;
mod validate;

pub use client::*;
pub use models::*;
/// 重新导出 common 公共类型。这些类型与 [`tencent_cloud_common`] 中的定义是同一类型。
pub use tencent_cloud_common::{
    ClientProfile, Credential, CredentialHandle, HttpClient, HttpProfile, Region, SdkError,
    SdkResponse, SdkResult,
};
pub use util::{decode_standard, encode_standard};

/// KMS 客户端。推荐使用此名称；[`Client`] 是同一类型的原名称。
pub type KmsClient = Client;

use serde::Serialize;
use tencent_cloud_common::SdkRequest;

/// KMS 接口版本，固定值 `"2019-01-18"`。
pub(crate) const API_VERSION: &str = "2019-01-18";

/// 腾讯云 KMS service 名称（用于 TC3 签名）。
pub(crate) const SERVICE_NAME: &str = "kms";

/// 构造一个 kms 服务的 [`SdkRequest`]，自动填充 service/version。
///
/// `region` 由 [`KmsClient::execute`](crate::KmsClient) 在发送前用客户端绑定的 region 注入。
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
            std::any::TypeId::of::<KmsClient>(),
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
        "GenerateRandom",
        "UnbindCloudResource",
        "BindCloudResource",
        "UpdateDataKeyName",
        "UpdateDataKeyDescription",
        "ScheduleDataKeyDeletion",
        "ListDataKeys",
        "ListDataKeyDetail",
        "ImportDataKey",
        "GetDataKeyPlaintext",
        "GetDataKeyCiphertextBlob",
        "EnableDataKeys",
        "EnableDataKey",
        "DisableDataKeys",
        "DisableDataKey",
        "ImportKeyMaterial",
        "GetParametersForImport",
        "DescribeDataKeys",
        "DeleteImportedKeyMaterial",
        "CancelDataKeyDeletion",
        "DescribeDataKey",
        "RotateKey",
        "UpdateKeyDescription",
        "UpdateAlias",
        "ReEncrypt",
        "ListKeys",
        "ListKeyDetail",
        "CancelKeyArchive",
        "GetServiceStatus",
        "ArchiveKey",
        "GetKeyRotationStatus",
        "GenerateDataKey",
        "Encrypt",
        "PostQuantumCryptoEncrypt",
        "EnableKeys",
        "PostQuantumCryptoDecrypt",
        "EnableKeyRotation",
        "EnableKey",
        "DisableKeys",
        "DisableKeyRotation",
        "DisableKey",
        "DescribeKeys",
        "DescribeKey",
        "Decrypt",
        "CreateKey",
        "ScheduleKeyDeletion",
        "CancelKeyDeletion",
        "ListAlgorithms",
        "GetRegions",
        "VerifyByAsymmetricKey",
        "SignByAsymmetricKey",
        "PostQuantumCryptoVerify",
        "PostQuantumCryptoSign",
        "GetPublicKey",
        "AsymmetricSm2Decrypt",
        "AsymmetricRsaDecrypt",
        "EncryptByWhiteBox",
        "EnableWhiteBoxKeys",
        "EnableWhiteBoxKey",
        "DisableWhiteBoxKeys",
        "DisableWhiteBoxKey",
        "DescribeWhiteBoxServiceStatus",
        "DescribeWhiteBoxKeyDetails",
        "DescribeWhiteBoxKey",
        "DescribeWhiteBoxDecryptKey",
        "DeleteWhiteBoxKey",
        "CreateWhiteBoxKey",
        "OverwriteWhiteBoxDeviceFingerprints",
        "DescribeWhiteBoxDeviceFingerprints",
        "CreateKmsInstance",
    ];

    #[test]
    fn new_sdk_request_fills_service_version_action() {
        let req = new_sdk_request(
            "GenerateRandom",
            GenerateRandomRequest::builder().number_of_bytes(16).build(),
        );
        assert_eq!(req.action(), "GenerateRandom");
        assert_eq!(req.service(), "kms");
        assert_eq!(req.version(), "2019-01-18");
        assert!(req.region().is_none());
        assert!(req.payload().is_some());
    }

    #[test]
    fn all_api_actions_build_kms_v2019_envelope() {
        assert_eq!(API_ACTIONS.len(), 70);
        for action in API_ACTIONS {
            let req = new_sdk_request(action, serde_json::json!({}));
            assert_eq!(&req.action(), action);
            assert_eq!(req.service(), SERVICE_NAME);
            assert_eq!(req.version(), API_VERSION);
            assert!(
                req.region().is_none(),
                "{action}: region must stay unset until Client::execute"
            );
        }
    }

    #[test]
    fn api_rs_action_literals_match_registry() {
        let api_src = include_str!("api.rs");
        let mut from_source = Vec::new();
        for line in api_src.lines() {
            let Some(rest) = line.trim().strip_prefix("let req = new_sdk_request(\"") else {
                continue;
            };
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
    fn bind_request_region_sets_business_region() {
        let mut req = new_sdk_request(
            "Encrypt",
            EncryptRequest::builder()
                .key_id("k1")
                .plaintext("dGVzdAo=")
                .build(),
        );
        assert!(req.region().is_none());
        client::bind_request_region(&mut req, &Region::Guangzhou);
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
        assert_eq!(req.action(), "Encrypt");
        assert_eq!(req.version(), API_VERSION);
    }

    #[test]
    fn encrypt_request_matches_official_sample_shape() {
        // 官方文档示例：https://cloud.tencent.com/document/product/573/34420
        let req = EncryptRequest::builder()
            .key_id("93866e69-9755-11ef-8e65-52540089bc41")
            .plaintext("dGVzdAo=")
            .encryption_context(r#"{"key1":"value1"}"#)
            .build();
        let envelope = new_sdk_request("Encrypt", req);
        assert_eq!(envelope.action(), "Encrypt");
        let body = serde_json::to_value(envelope.payload().as_ref().unwrap()).unwrap();
        assert_eq!(body["KeyId"], "93866e69-9755-11ef-8e65-52540089bc41");
        assert_eq!(body["Plaintext"], "dGVzdAo=");
        assert_eq!(body["EncryptionContext"], r#"{"key1":"value1"}"#);
    }

    #[test]
    fn public_models_are_non_exhaustive() {
        let sources: &[(&str, &str)] = &[
            ("models.rs", include_str!("models.rs")),
            ("types.rs", include_str!("types.rs")),
        ];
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
