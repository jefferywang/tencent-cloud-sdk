//! 证书相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `ApplyFreeCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/124807>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ApplyFreeCertificateRequest {
    /// 站点ID。
    #[builder(into)]
    pub zone_id: String,
    /// 申请免费证书的目标域名。
    #[builder(into)]
    pub domain: String,
    /// 申请免费证书的验证方式，详细验证方式说明参考[免费证书申请方式说明文档](https://cloud.tencent.com/document/product/1552/90437) ，相关取值有： http_challenge：HTTP 访问文件验证方式，通过 HTTP 访问域名指定 URL
    /// 获取文件信息以完成免费证书申请验证； dns_challenge：DNS 委派验证方式，通过添加指定的主机记录解析指向 EdgeOne 以完成免费证书申请验证。
    /// 注意：在触发本接口后，你需要根据返回的验证信息，完成验证内容配置。配置完成后，还需要通过 检查免费证书申请结果 接口进行验证，验证通过后，即可申请成功。在免费证书申请成功后，你可以调用
    /// 配置域名证书 接口为当前域名部署免费证书。
    #[builder(into)]
    pub verification_method: String,
}

/// `ApplyFreeCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/124807>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApplyFreeCertificateResponse {
    /// 当 VerificationMethod 为 dns_challenge 时，域名申请免费证书的相关验证信息。
    pub dns_verification: Option<DnsVerification>,
    /// 当 VerificationMethod 为 http_challenge 时，域名申请免费证书的相关验证信息。
    pub file_verification: Option<FileVerification>,
}

/// `CheckFreeCertificateVerificationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/124806>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckFreeCertificateVerificationRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 加速域名，该域名为[申请免费证书](https://cloud.tencent.com/document/product/1552/124807)时使用的域名。
    #[builder(into)]
    pub domain: String,
}

/// `CheckFreeCertificateVerificationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/124806>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckFreeCertificateVerificationResponse {
    /// 免费证书申请成功时，该证书颁发给的域名。 注意：一个域名只允许申请一本免费证书， 如果已经有泛域名申请了免费证书的情况下，其子域名会匹配使用该泛域名证书。
    pub common_name: Option<String>,
    /// 免费证书申请成功时，该证书使用的签名算法，当前仅支持 RSA 2048。
    pub signature_algorithm: Option<String>,
    /// 免费证书申请成功时，该证书的过期时间。时间为世界标准时间（UTC）， 遵循 ISO 8601 标准的日期和时间格式。
    pub expire_time: Option<String>,
}

/// `ModifyHostsCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/80764>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyHostsCertificateRequest {
    /// 站点 ID。
    #[builder(into)]
    pub zone_id: String,
    /// 需要修改证书配置的加速域名。
    #[builder(into)]
    pub hosts: Vec<String>,
    /// 配置服务端证书的模式，取值有： disable：不配置服务端证书； eofreecert：通过自动验证申请免费证书并部署。验证方式详见：[申请免费证书支持的验证方式](https://cloud.tencent.com/document/product/1552/90437) – 在 NS 或者 DNSPod
    /// 托管接入模式下，仅支持自动验证的方式申请免费证书。 – 当免费证书申请失败时会导致证书部署失败，您可以通过 检查免费证书申请结果 接口获取申请失败原因。
    /// eofreecert_manual：部署 DNS 委派验证或者文件验证申请的免费证书。在部署免费证书前，您需要触发 申请免费证书
    /// 接口申请免费证书。在免费证书申请成功后，你可以通过该枚举值对免费证书进行部署； 注意：在对免费证书部署时，需要保证当前已存在申请成功的免费证书。您可以通过 检查免费证书申请结果
    /// 接口检查当前是否已存在申请成功的免费证书。 sslcert：配置 SSL 托管服务端证书。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub mode: Option<String>,
    /// SSL 证书配置，本参数仅在 mode 为 sslcert 时生效，传入对应证书的 CertId 即可。您可以前往 [SSL 证书列表](https://console.cloud.tencent.com/ssl) 查看 CertId。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub server_cert_info: Option<Vec<ServerCertInfo>>,
    /// 在边缘双向认证场景下，该字段为客户端的 CA 证书，部署在 EO 节点内，用于客户端对 EO 节点进行认证。默认关闭，不填写表示保持原有配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub client_cert_info: Option<MutualTLS>,
    /// 用于分别开启/关闭回源双向认证和源站证书校验。默认关闭，不填写表示保持原有配置。回源双向认证配置当前为白名单内侧中，如需使用，请[联系我们](https://cloud.tencent.com/online-service)。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub upstream_cert_info: Option<UpstreamCertInfo>,
}
