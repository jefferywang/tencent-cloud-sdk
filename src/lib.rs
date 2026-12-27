//! # 腾讯云 Rust SDK 门面
//!
//! 本 crate 提供统一入口 [`tencent-cloud`](crate)。按 feature 打开需要的产品后，
//! 只需依赖这一个 crate，即可同时使用公共类型和对应产品模块。
//!
//! 各产品 crate 仍可独立依赖。门面重新导出的类型与产品 crate、[`tencent_cloud_common`]
//! 中的定义是同一类型。
//!
//! ## 安装
//!
//! ```toml
//! [dependencies]
//! tencent-cloud = { version = "0.2.0", features = ["cvm", "sms"] }
//! tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
//! ```
//!
//! 默认启用 `rustls`。产品模块默认关闭，需要显式打开对应 feature。
//!
//! ## 快速开始
//!
//! ```no_run
//! # #[cfg(feature = "cvm")]
//! # {
//! use tencent_cloud::cvm::{CvmClient, DescribeInstancesRequest};
//! use tencent_cloud::{Credential, Region};
//!
//! # async fn example() -> tencent_cloud::SdkResult<()> {
//! let credential = Credential::builder()
//!     .secret_id("AKIDxxxxxxxx")
//!     .secret_key("xxxxxxxx")
//!     .build();
//!
//! let client = CvmClient::new(credential, Region::Guangzhou)?;
//! let resp = client
//!     .describe_instances(DescribeInstancesRequest::builder().limit(20u64).build())
//!     .await?;
//! println!("RequestId: {}, total={}", resp.request_id(), resp.total_count);
//! # Ok(())
//! # }
//! # }
//! ```
//!
//! ## Feature Flags
//!
//! | Feature | 默认 | 说明 |
//! |---|---|---|
//! | `rustls` | 是 | TLS 后端，转发给 common 与已启用的产品 crate |
//! | `native-tls` | 否 | 系统 TLS 后端。与 `rustls` 互斥，启用时需配合 `default-features = false` |
//! | `tracing` | 否 | 在请求发送链路输出脱敏后的 span / 事件 |
//! | `cam` | 否 | CAM 策略模型 |
//! | `captcha` | 否 | 验证码 |
//! | `cdb` | 否 | 云数据库 MySQL |
//! | `cls` | 否 | 日志服务 |
//! | `cos` | 否 | 对象存储 |
//! | `cos-ci` / `cos-vector` / `cos-batch` / `cos-crypto` / `cos-crypto-kms` / `cos-full` | 否 | COS 可选模块；会同时启用 `cos` |
//! | `cvm` | 否 | 云服务器 |
//! | `dnspod` | 否 | DNS 解析 DNSPod |
//! | `kms` | 否 | 密钥管理系统 |
//! | `lighthouse` | 否 | 轻量应用服务器 |
//! | `sms` | 否 | 短信 |
//! | `ssl` | 否 | SSL 证书 |
//! | `sts` | 否 | 安全凭证服务；会同时启用 `cam` |
//! | `teo` | 否 | 边缘安全加速 |
//! | `tke` | 否 | 容器服务 |
//! | `vod` | 否 | 云点播 |
//! | `full` | 否 | 打开全部产品与 COS 可选模块（不含 `tracing`） |
//! | `reqwest` | 否 | 打开 `HttpClient::from_reqwest`，允许注入已有 `reqwest::Client` |
//!
//! 推荐使用各产品模块中的 `CvmClient`、`SmsClient` 等名称。原 `Client` 仍可用。

#![warn(missing_docs)]

#[cfg(all(feature = "rustls", feature = "native-tls"))]
compile_error!(
    "features `rustls` and `native-tls` are mutually exclusive; enable `native-tls` with `default-features = false`"
);

#[cfg(not(any(feature = "rustls", feature = "native-tls")))]
compile_error!("enable either feature `rustls` or `native-tls`");

/// 公共内核。需要 [`SdkClient`](tencent_cloud_common::SdkClient) 等底层类型时从此模块引入。
pub use tencent_cloud_common as common;

/// 重新导出 common 公共类型。这些类型与 [`tencent_cloud_common`] 中的定义是同一类型。
pub use tencent_cloud_common::{
    ClientProfile, Credential, CredentialHandle, HttpClient, HttpProfile, Region, SdkError,
    SdkResponse, SdkResult, TransportError, TransportErrorKind,
};

/// CAM 策略模型。启用 feature `cam` 或 `sts` 后可用。
#[cfg(feature = "cam")]
pub use tencent_cloud_cam as cam;

/// 验证码。启用 feature `captcha` 后可用。
#[cfg(feature = "captcha")]
pub use tencent_cloud_captcha as captcha;

/// 云数据库 MySQL。启用 feature `cdb` 后可用。
#[cfg(feature = "cdb")]
pub use tencent_cloud_cdb as cdb;

/// 日志服务。启用 feature `cls` 后可用。
#[cfg(feature = "cls")]
pub use tencent_cloud_cls as cls;

/// 对象存储。启用 feature `cos` 后可用。
#[cfg(feature = "cos")]
pub use tencent_cloud_cos as cos;

/// 云服务器。启用 feature `cvm` 后可用。
#[cfg(feature = "cvm")]
pub use tencent_cloud_cvm as cvm;

/// DNS 解析。启用 feature `dnspod` 后可用。
#[cfg(feature = "dnspod")]
pub use tencent_cloud_dnspod as dnspod;

/// 密钥管理系统。启用 feature `kms`、`cos-crypto-kms` 或 `cos-full` 后可用。
#[cfg(feature = "kms")]
pub use tencent_cloud_kms as kms;

/// 轻量应用服务器。启用 feature `lighthouse` 后可用。
#[cfg(feature = "lighthouse")]
pub use tencent_cloud_lighthouse as lighthouse;

/// 短信。启用 feature `sms` 后可用。
#[cfg(feature = "sms")]
pub use tencent_cloud_sms as sms;

/// SSL 证书。启用 feature `ssl` 后可用。
#[cfg(feature = "ssl")]
pub use tencent_cloud_ssl as ssl;

/// 安全凭证服务。启用 feature `sts` 后可用。
#[cfg(feature = "sts")]
pub use tencent_cloud_sts as sts;

/// 边缘安全加速。启用 feature `teo` 后可用。
#[cfg(feature = "teo")]
pub use tencent_cloud_teo as teo;

/// 容器服务。启用 feature `tke` 后可用。
#[cfg(feature = "tke")]
pub use tencent_cloud_tke as tke;

/// 云点播。启用 feature `vod` 后可用。
#[cfg(feature = "vod")]
pub use tencent_cloud_vod as vod;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reexports_common_types() {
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
        assert_eq!(
            std::any::TypeId::of::<CredentialHandle>(),
            std::any::TypeId::of::<common::CredentialHandle>()
        );
        assert_eq!(
            std::any::TypeId::of::<HttpClient>(),
            std::any::TypeId::of::<common::HttpClient>()
        );
    }

    #[cfg(feature = "cvm")]
    #[test]
    fn cvm_module_reexports_same_client_and_types() {
        assert_eq!(
            std::any::TypeId::of::<cvm::CvmClient>(),
            std::any::TypeId::of::<cvm::Client>()
        );
        assert_eq!(
            std::any::TypeId::of::<cvm::Credential>(),
            std::any::TypeId::of::<Credential>()
        );
        assert_eq!(
            std::any::TypeId::of::<cvm::Region>(),
            std::any::TypeId::of::<Region>()
        );
    }

    #[cfg(feature = "sts")]
    #[test]
    fn sts_feature_also_enables_cam() {
        let _policy = cam::Policy::builder().statement(Vec::new()).build();
        assert_eq!(
            std::any::TypeId::of::<sts::StsClient>(),
            std::any::TypeId::of::<sts::Client>()
        );
    }

    #[cfg(feature = "cos")]
    #[test]
    fn cos_module_reexports_same_credential() {
        assert_eq!(
            std::any::TypeId::of::<cos::Credential>(),
            std::any::TypeId::of::<Credential>()
        );
        assert_eq!(
            std::any::TypeId::of::<cos::CosClient>(),
            std::any::TypeId::of::<tencent_cloud_cos::CosClient>()
        );
    }
}
