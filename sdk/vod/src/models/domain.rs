//! 域名管理相关接口 — 请求 / 响应与相关数据类型。

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use super::common::expose_option_secret;

/// 域名的地区加速信息
///
/// 被如下接口引用：DescribeVodDomains。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AccelerateAreaInfo {
    /// 加速地区，可选值：`Chinese Mainland`（中国境内，不包含港澳台）、`Outside Chinese Mainland`（中国境外）。示例值：`Chinese Mainland`
    pub area: Option<String>,
    /// 腾讯禁用原因，可选值：`ForLegalReasons`（因法律原因导致关闭加速）、`ForOverdueBills`（因欠费停服导致关闭加速）。示例值：`ForLegalReasons`
    pub tencent_disable_reason: Option<String>,
    /// 加速域名对应的 CNAME 域名。示例值：`www.test.com`
    pub tencent_edge_domain: Option<String>,
}

/// CDN 日志信息
///
/// 被如下接口引用：DescribeCdnLogs。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CdnLogInfo {
    /// 日志所属日期，格式为：yyyy-MM-dd。示例值：`2018-03-01`
    pub date: Option<String>,
    /// 日志名称，格式为：日期小时-域名。示例值：`example.com`
    pub name: Option<String>,
    /// 日志下载链接，24小时内下载有效。示例值：`http://test.com`
    pub url: Option<String>,
    /// 日志起始时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub start_time: Option<String>,
    /// 日志结束时间，使用 ISO 日期格式。示例值：`2018-10-01T18:00:00+08:00`
    pub end_time: Option<String>,
}

/// DNS解析验证信息
///
/// 被如下接口引用：CreateDomainVerifyRecord。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DNSVerifyInfo {
    /// 子解析。示例值：`_cdnauth`
    pub sub_domain: Option<String>,
    /// 解析值。示例值：`2023091115xxxxxx63d1d6c8595`
    pub record: Option<String>,
    /// 解析类型。示例值：`txt`
    pub record_type: Option<String>,
}

/// 文件验证信息
///
/// 被如下接口引用：CreateDomainVerifyRecord。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct FileVerifyInfo {
    /// 文件验证 URL 指引。示例值：`http://xxx.com/verification.html`
    pub file_verify_url: Option<String>,
    /// 文件校验域名列表。示例值：`["xxx.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub file_verify_domains: Vec<String>,
    /// 文件校验文件名。示例值：`verification.html`
    pub file_verify_name: Option<String>,
}

/// 域名 HTTPS 配置信息
///
/// 被如下接口引用：DescribeVodDomains。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainHTTPSConfig {
    /// 证书过期时间。格式按照 ISO 8601 标准表示。参数格式：YYYY-MM-DDThh:mm:ss+08:00。示例值：`2018-10-01T18:00:00+08:00`
    pub cert_expire_time: Option<String>,
    /// 腾讯云 SSL 产品中的证书 ID。示例值：`xxx234xxx`
    pub cloud_cert_id: Option<String>,
}

/// 域名 QUIC 配置信息
///
/// 被如下接口引用：DescribeVodDomains, ModifyVodDomainConfig。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainQUICConfig {
    /// QUIC 配置状态，可选值：`Enabled`（启用）、`Disabled`（禁用）。示例值：`Enabled`
    #[builder(into)]
    pub status: Option<String>,
}

/// Referer 防盗链配置
///
/// 被如下接口引用：DescribeVodDomains, ModifyVodDomainConfig。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RefererAuthPolicy {
    /// Referer 防盗链设置状态，可选值：`Enabled`（启用）、`Disabled`（禁用）。示例值：`Enabled`
    #[builder(into)]
    pub status: Option<String>,
    /// Referer 校验类型，可选值：`Black`（黑名单）、`White`（白名单）。当 Status 取值为 Enabled 时，AuthType 必须赋值。示例值：`Black`
    #[builder(into)]
    pub auth_type: Option<String>,
    /// 用于校验的 Referer 列表，最大支持 400 个 Referer。当 Status 取值为 Enabled 时，Referers 不能为空数组。示例值：`["abc.test.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    #[builder(into)]
    pub referers: Vec<String>,
    /// 是否允许空 Referer 访问本域名，可选值：`Yes`、`No`。当 Status 取值为 Enabled 时，BlankRefererAllowed 必须赋值。示例值：`Yes`
    #[builder(into)]
    pub blank_referer_allowed: Option<String>,
}

/// 基于签名的 Key 防盗链信息
///
/// 被如下接口引用：DescribeVodDomains, ModifyVodDomainConfig。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UrlSignatureAuthPolicy {
    /// Key 防盗链设置状态，可选值：`Enabled`（启用）、`Disabled`（禁用）。示例值：`Enabled`
    #[builder(into)]
    pub status: Option<String>,
    /// Key 防盗链中用于生成签名的密钥。EncryptedKey 字符串的长度为8~40个字节，不能包含不可见字符。敏感字段，受 [`SecretString`] 保护。示例值：`MyEncryptedKey`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub encrypted_key: Option<SecretString>,
}

impl std::fmt::Debug for UrlSignatureAuthPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UrlSignatureAuthPolicy")
            .field("status", &self.status)
            .field("encrypted_key", &self.encrypted_key.as_ref().map(|_| "***"))
            .finish()
    }
}

impl UrlSignatureAuthPolicy {
    /// 暴露 Key 防盗链签名密钥明文。
    pub fn encrypted_key(&self) -> Option<&str> {
        expose_option_secret(&self.encrypted_key)
    }
}

/// IP 访问限制规则，当前支持配置 IP 黑名单和白名单。
///
/// 被如下接口引用：DescribeVodDomains, ModifyVodDomainConfig。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct IPFilterPolicy {
    /// IP 访问限制状态，可选值：`Enabled`（启用）、`Disabled`（禁用）。示例值：`Enabled`
    #[builder(into)]
    pub status: Option<String>,
    /// IP 访问限制类型：`Black`（黑名单）、`White`（白名单）。当 Status 取值为 Enabled 时，FilterType 必须赋值。示例值：`Black`
    #[builder(into)]
    pub filter_type: Option<String>,
    /// IP 列表，支持 IPv4、IPv6 或网段格式；最多可填充 200 个 IP 或网段。当 Status 取值为 Enabled 时，IPList 必须赋值。示例值：`["1.1.1.1"]`
    #[serde(
        rename = "IPList",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    #[builder(into)]
    pub ip_list: Vec<String>,
}

/// 域名信息
///
/// 被如下接口引用：DescribeVodDomains。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/31773>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainDetailInfo {
    /// 域名名称。示例值：`www.text.com`
    pub domain: Option<String>,
    /// 加速地区信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub accelerate_area_infos: Vec<AccelerateAreaInfo>,
    /// 部署状态，取值有：`Online`（上线）、`Deploying`（部署中）、`Locked`（锁定中，出现该状态时，无法对该域名进行部署变更）。示例值：`Online`
    pub deploy_status: Option<String>,
    /// HTTPS 配置信息。
    #[serde(rename = "HTTPSConfig")]
    pub https_config: Option<DomainHTTPSConfig>,
    /// Key 防盗链配置信息。
    pub url_signature_auth_policy: Option<UrlSignatureAuthPolicy>,
    /// Referer 防盗链配置信息。
    pub referer_auth_policy: Option<RefererAuthPolicy>,
    /// 域名添加到腾讯云点播系统中的时间。格式按照 ISO 8601 标准表示。示例值：`2018-10-01T18:00:00+08:00`
    pub create_time: Option<String>,
    /// 域名 QUIC 配置信息。
    #[serde(rename = "QUICConfig")]
    pub quic_config: Option<DomainQUICConfig>,
    /// IP 访问限制配置信息。
    #[serde(rename = "IPFilterPolicy")]
    pub ip_filter_policy: Option<IPFilterPolicy>,
    /// 域名类型，取值有：`VOD`（使用 VOD 产品分发的域名）、`EdgeOne`（使用 EdgeOne 产品分发的域名）。示例值：`VOD`
    pub r#type: Option<String>,
}

/// `CreateVodDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/61482>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateVodDomainRequest {
    /// 需要接入点播的加速域名。注意：不支持填写泛域名。示例值：`myexample.com`
    #[builder(into)]
    pub domain: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 需要开启 CDN 加速的区域：`Chinese Mainland`（中国境内，不包含港澳台）、`Outside Chinese Mainland`（中国境外）、`Global`（全球范围）。如果没有设置 AccelerateArea，点播会根据用户在腾讯云设置的地域信息自动开通中国境内或者中国境外的 CDN 加速。开启中国境内加速的域名，需要先备案域名。示例值：`Chinese Mainland`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub accelerate_area: Option<String>,
    /// 域名类型，取值有：`VOD`（使用 VOD 产品分发的域名）、`EdgeOne`（使用 EdgeOne 产品分发的域名）。不填默认取值为 VOD。示例值：`VOD`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
}

/// `DeleteVodDomainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/61481>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteVodDomainRequest {
    /// 要删除的点播加速域名。示例值：`myexample.com`
    #[builder(into)]
    pub domain: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeCdnLogsRequest` 请求参数
///
/// 本接口支持通过 `Offset` / `Limit` 分页拉取日志下载链接。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/47706>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCdnLogsRequest {
    /// 域名。示例值：`example.com`
    #[builder(into)]
    pub domain_name: String,
    /// 获取日志起始时间点，使用 ISO 日期格式。参数格式：YYYY-MM-DDThh:mm:ssZ。示例值：`2018-12-01T16:00:00Z`
    #[builder(into)]
    pub start_time: String,
    /// 结束时间需大于起始时间；使用 ISO 日期格式。参数格式：YYYY-MM-DDThh:mm:ssZ。示例值：`2018-12-03T16:00:00Z`
    #[builder(into)]
    pub end_time: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 分页拉取的最大返回结果数。默认值：100；最大值：1000。示例值：`100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页拉取的起始偏移量。默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
}

/// `DescribeCdnLogsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/47706>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCdnLogsResponse {
    /// 日志下载链接总数量。示例值：`5`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 海外CDN节点的日志下载列表。如果域名没有开启海外加速，忽略该参数。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub oversea_cdn_logs: Vec<CdnLogInfo>,
    /// 国内CDN节点的日志下载列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domestic_cdn_logs: Vec<CdnLogInfo>,
}

/// `DescribeVodDomainsRequest` 请求参数
///
/// 本接口支持通过 `Offset` / `Limit` 分页拉取域名列表。
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/54176>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeVodDomainsRequest {
    /// 域名列表。当该字段不填时，则默认列出所有域名信息。本字段限制如下：域名个数最大为 20。示例值：`["myexample.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domains: Option<Vec<String>>,
    /// 分页拉取的最大返回结果数。默认值：20。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<u64>,
    /// 分页拉取的起始偏移量。默认值：0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<u64>,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `DescribeVodDomainsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/54176>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeVodDomainsResponse {
    /// 域名总数量。示例值：`5`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub total_count: u64,
    /// 域名信息列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain_set: Vec<DomainDetailInfo>,
}

/// `ModifyVodDomainAccelerateConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/61480>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyVodDomainAccelerateConfigRequest {
    /// 需要设置加速配置的域名。示例值：`abc.com`
    #[builder(into)]
    pub domain: String,
    /// 区域，可选值：`Chinese Mainland`（中国境内，不包含港澳台）、`Outside Chinese Mainland`（中国境外）、`Global`（全球范围）。示例值：`Chinese Mainland`
    #[builder(into)]
    pub area: String,
    /// 开启或者关闭所选区域的域名加速，可选值：`Enabled`（开启）、`Disabled`（关闭）。开启中国境内加速的域名，需要先备案域名。示例值：`Enabled`
    #[builder(into)]
    pub status: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `SetVodDomainCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/102015>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SetVodDomainCertificateRequest {
    /// 域名。示例值：`xxx.test.com`
    #[builder(into)]
    pub domain: String,
    /// 本次接口调用的操作类型，可选值：`Set`（设置域名的 HTTPS 所需证书）、`Clear`（清空域名 HTTPS 配置，清空后该域名无法支持 HTTPS 访问）。示例值：`Set`
    #[builder(into)]
    pub operation: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 腾讯云SSL 上传的证书 ID。清空域名 HTTPS 配置时无需填写该字段。示例值：`K**7`
    #[serde(rename = "CertID", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cert_id: Option<String>,
}

/// `ModifyVodDomainConfigRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/61479>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyVodDomainConfigRequest {
    /// 域名。示例值：`myexample.com`
    #[builder(into)]
    pub domain: String,
    /// 点播应用 ID。从2023年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`251007502`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// Referer 防盗链规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referer_auth_policy: Option<RefererAuthPolicy>,
    /// Key 防盗链规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_signature_auth_policy: Option<UrlSignatureAuthPolicy>,
    /// QUIC 配置。
    #[serde(rename = "QUICConfig", skip_serializing_if = "Option::is_none")]
    pub quic_config: Option<DomainQUICConfig>,
    /// IP 访问限制规则。
    #[serde(rename = "IPFilterPolicy", skip_serializing_if = "Option::is_none")]
    pub ip_filter_policy: Option<IPFilterPolicy>,
}

/// `CreateDomainVerifyRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/97950>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateDomainVerifyRecordRequest {
    /// 需要接入点播的加速域名。示例值：`abc.com`
    #[builder(into)]
    pub domain: String,
    /// 点播应用 ID。从2024年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
}

/// `CreateDomainVerifyRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/97950>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateDomainVerifyRecordResponse {
    /// DNS解析信息
    #[serde(rename = "DNSVerifyInfo")]
    pub dns_verify_info: Option<DNSVerifyInfo>,
    /// 文件验证信息
    pub file_verify_info: Option<FileVerifyInfo>,
}

/// `VerifyDomainRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/97948>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct VerifyDomainRecordRequest {
    /// 需要接入点播的加速域名。示例值：`abc.com`
    #[builder(into)]
    pub domain: String,
    /// 点播应用 ID。从2024年12月25日起开通点播的客户，如访问点播应用中的资源（无论是默认应用还是新创建的应用），必须将该字段填写为应用 ID。示例值：`1490012345`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sub_app_id: Option<u64>,
    /// 验证方式：`dns`（DNS 解析验证）、`file`（文件验证）。默认值：dns。示例值：`dns`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub verify_type: Option<String>,
}

/// `VerifyDomainRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/266/97948>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VerifyDomainRecordResponse {
    /// 是否验证成功。示例值：`true`
    pub result: Option<bool>,
}
