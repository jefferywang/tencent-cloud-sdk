//! 分发相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use super::common::expose_option_secret;

/// 华曦达（SDMC）相关的 DRM 密钥提供商信息。
///
/// 被如下接口引用：DescribeDrmKeyProviderInfo, SetDrmKeyProviderInfo。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SDMCDrmKeyProviderInfo {
    /// 华曦达分配的用户 ID。最大长度为128个字符。示例值：`123**456`
    #[builder(into)]
    pub uid: Option<String>,
    /// 华曦达分配的用户密钥 ID。最大长度为128个字符。敏感字段，受 [`SecretString`] 保护。示例值：`MySecretId`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub secret_id: Option<SecretString>,
    /// 华曦达分配的用户密钥内容。最大长度为128个字符。敏感字段，受 [`SecretString`] 保护。示例值：`MySecretKey`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub secret_key: Option<SecretString>,
    /// 华曦达分配的 FairPlay 证书地址。该地址需使用 HTTPS 协议，最大长度为1024个字符。示例值：`https://xx/fairplay.cer`
    #[builder(into)]
    pub fair_play_certificate_url: Option<String>,
}

impl std::fmt::Debug for SDMCDrmKeyProviderInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SDMCDrmKeyProviderInfo")
            .field("uid", &self.uid)
            .field("secret_id", &self.secret_id.as_ref().map(|_| "***"))
            .field("secret_key", &self.secret_key.as_ref().map(|_| "***"))
            .field("fair_play_certificate_url", &self.fair_play_certificate_url)
            .finish()
    }
}

impl SDMCDrmKeyProviderInfo {
    /// 暴露华曦达用户密钥 ID 明文。
    pub fn secret_id(&self) -> Option<&str> {
        expose_option_secret(&self.secret_id)
    }

    /// 暴露华曦达用户密钥内容明文。
    pub fn secret_key(&self) -> Option<&str> {
        expose_option_secret(&self.secret_key)
    }
}

/// `DescribeDefaultDistributionConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/104040>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDefaultDistributionConfigRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeDefaultDistributionConfigResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/104040>
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDefaultDistributionConfigResponse {
    /// 分发配置的域名。示例值：`test.vod2.myqcloud.com`
    pub domain: Option<String>,
    /// 分发配置的协议，为 HTTP 或 HTTPS。示例值：`HTTPS`
    pub scheme: Option<String>,
    /// 播放密钥，由大小写字母（a - Z）或者数字（0 - 9）组成，长度在8 - 20个字符之间。敏感字段，受 [`SecretString`] 保护。示例值：`PlayKey`
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub play_key: Option<SecretString>,
}

impl std::fmt::Debug for DescribeDefaultDistributionConfigResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DescribeDefaultDistributionConfigResponse")
            .field("domain", &self.domain)
            .field("scheme", &self.scheme)
            .field("play_key", &self.play_key.as_ref().map(|_| "***"))
            .finish()
    }
}

impl DescribeDefaultDistributionConfigResponse {
    /// 暴露播放密钥明文。
    pub fn play_key(&self) -> Option<&str> {
        expose_option_secret(&self.play_key)
    }
}

/// `ModifyDefaultDistributionConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/104039>
#[derive(Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyDefaultDistributionConfigRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 分发域名，取值为点播域名列表里的域名。不填或者填空，表示不修改域名。示例值：`example.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 分发协议，取值为 HTTP 或者 HTTPS。示例值：`HTTPS`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub scheme: Option<String>,
    /// 播放密钥，由大小写字母（a - Z）或者数字（0 - 9）组成，长度在8 - 20个字符之间。敏感字段，受 [`SecretString`] 保护。示例值：`PlayKey2023`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub play_key: Option<SecretString>,
}

impl std::fmt::Debug for ModifyDefaultDistributionConfigRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModifyDefaultDistributionConfigRequest")
            .field("sub_app_id", &self.sub_app_id)
            .field("domain", &self.domain)
            .field("scheme", &self.scheme)
            .field("play_key", &self.play_key.as_ref().map(|_| "***"))
            .finish()
    }
}

impl ModifyDefaultDistributionConfigRequest {
    /// 暴露播放密钥明文。
    pub fn play_key(&self) -> Option<&str> {
        expose_option_secret(&self.play_key)
    }
}

/// `DescribeDrmKeyProviderInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/79586>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDrmKeyProviderInfoRequest {
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeDrmKeyProviderInfoResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/79586>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDrmKeyProviderInfoResponse {
    /// 华曦达（SDMC）相关的 DRM 密钥提供商信息。华曦达服务后续逐步下线，请使用VOD DRM加密服务。
    #[serde(rename = "SDMCInfo")]
    pub sdmc_info: Option<SDMCDrmKeyProviderInfo>,
}

/// `PushUrlCacheRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/35481>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PushUrlCacheRequest {
    /// 预热的 URL 列表，单次最多指定20个 URL。示例值：`["xxx/1.mp4", "xxx/2.mp4"]`
    #[builder(into)]
    pub urls: Vec<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `RefreshUrlCacheRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/75729>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RefreshUrlCacheRequest {
    /// 刷新的 URL 列表，单次最多指定20个 URL。示例值：`["http://example.com/b7364ee0vodgzp1000000000/1c32a5e74424135347123456789/f0.mp4"]`
    #[builder(into)]
    pub urls: Vec<String>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `SetDrmKeyProviderInfoRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/79585>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SetDrmKeyProviderInfoRequest {
    /// 华曦达（SDMC）相关的 DRM 密钥提供商信息。华曦达服务后续逐步下线，请使用VOD DRM加密服务。
    #[serde(rename = "SDMCInfo", skip_serializing_if = "Option::is_none")]
    pub sdmc_info: Option<SDMCDrmKeyProviderInfo>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1500000001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}
