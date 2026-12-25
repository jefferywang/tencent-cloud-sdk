//! 证书相关接口 — 请求 / 响应。
//!
//! 官方文档：<https://cloud.tencent.com/document/product/400/41681>

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `ApplyCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41678>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ApplyCertificateRequest {
    /// 证书域名验证方式：DNS_AUTO：自动添加域名 DNS 验证，需用户域名解析托管在『云解析 DNS』，且与申请证书归属同一个腾讯云账号；DNS：手动添加域名 DNS 验证；FILE：手动添加域名文件验证。示例值：`DNS`
    #[builder(into)]
    pub dv_auth_method: String,
    /// 证书绑定的域名。示例值：`tencent.com`
    #[builder(into)]
    pub domain_name: String,
    /// 证书关联的项目 ID。默认为 0（默认项目）。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
    /// 证书类型，可不传，目前仅支持类型 83。83 = TrustAsia C1 DV Free。示例值：`83`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub package_type: Option<String>,
    /// 证书订单关联邮箱。默认为腾讯云账号邮箱，不存在则关联固定邮箱。示例值：`ssl@tencent.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contact_email: Option<String>,
    /// 证书关联手机号码，不存在则关联固定手机号码。示例值：`188**778`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contact_phone: Option<String>,
    /// 证书有效期，默认 3（月），目前仅支持 3 个月。示例值：`3`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub validity_period: Option<String>,
    /// 加密算法，取值为 ECC、RSA，默认为 RSA。示例值：`RSA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr_encrypt_algo: Option<String>,
    /// 密钥对参数，RSA 仅支持 2048。ECC 仅支持 prime256v1。加密算法选择 ECC 时，此参数必填。示例值：`2048`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr_key_parameter: Option<String>,
    /// 私钥密码，目前仅使用在生成 jks、pfx 格式证书时密码；其他格式私钥证书未加密。敏感字段，受 [`SecretString`] 保护。示例值：`**`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub csr_key_password: Option<SecretString>,
    /// 证书别名。示例值：`**`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias: Option<String>,
    /// 旧证书 ID，用于证书续费（证书有效期在 30 天内，且未过期），会建立续费关系，可用于托管；不传则表示新申请证书。示例值：`LqQxgqUe`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
    /// 权益包 ID，用于免费证书扩容包使用，免费证书扩容包已下线。示例值：`pid****xsj`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub package_id: Option<String>,
    /// 签发后是否删除自动域名验证记录，默认为否；仅域名为 DNS_AUTO 验证类型支持传参。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_dns_auto_record: Option<bool>,
    /// 证书绑定的其他域名，待开放。目前不支持此参数。示例值：`["www.tencent.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_names: Option<Vec<String>>,
}

/// `ApplyCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41678>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApplyCertificateResponse {
    /// 新申请成功的证书 ID。示例值：`LqQxgqUe`
    pub certificate_id: Option<String>,
}

/// `CancelAuditCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/98528>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelAuditCertificateRequest {
    /// 证书 ID。示例值：`hehk**js`
    #[builder(into)]
    pub certificate_id: String,
}

/// `CancelAuditCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/98528>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CancelAuditCertificateResponse {
    /// 操作是否成功。示例值：`true`
    pub result: Option<bool>,
}

/// `CancelCertificateOrderRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41677>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelCertificateOrderRequest {
    /// 证书 ID。示例值：`heh**jsj`
    #[builder(into)]
    pub certificate_id: String,
}

/// `CancelCertificateOrderResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41677>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CancelCertificateOrderResponse {
    /// 取消订单成功的证书 ID。示例值：`hehk**jsj`
    pub certificate_id: Option<String>,
}

/// `CheckCertificateDomainVerificationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/110688>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckCertificateDomainVerificationRequest {
    /// 证书 ID。示例值：`Lmvo5PJy`
    #[builder(into)]
    pub certificate_id: String,
}

/// `CheckCertificateDomainVerificationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/110688>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckCertificateDomainVerificationResponse {
    /// 证书域名验证结果列表，证书若绑定了多个域名，则返回数组有多份。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub verification_results: Vec<DomainValidationResult>,
}

/// `CommitCertificateInformationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41676>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CommitCertificateInformationRequest {
    /// 待提交资料的付费证书 ID。示例值：`LqQxgqUe`
    #[builder(into)]
    pub certificate_id: String,
    /// 证书域名验证方式：DNS_AUTO、DNS、FILE。示例值：`DNS`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub verify_type: Option<String>,
}

/// `CommitCertificateInformationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41676>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CommitCertificateInformationResponse {
    /// CA 机构侧订单号。示例值：`hehuxsnsn**jjemxk`
    pub order_id: Option<String>,
    /// 证书状态。示例值：`0`
    pub status: Option<u64>,
}

/// `CompleteCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49322>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CompleteCertificateRequest {
    /// 证书 ID。示例值：`hey**js`
    #[builder(into)]
    pub certificate_id: String,
}

/// `CompleteCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49322>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CompleteCertificateResponse {
    /// 证书 ID。示例值：`yey**hhd`
    pub certificate_id: Option<String>,
}

/// `CreateCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49427>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCertificateRequest {
    /// 证书套餐类型。示例值：`3`
    pub product_id: u64,
    /// 证书包含的域名数量。多域名或者多泛域名证书类型必须大于 1。示例值：`1`
    pub domain_num: u64,
    /// 证书年限。支持多年期的证书才可以大于 1 年。示例值：`1`
    pub time_span: u64,
    /// 是否自动使用代金券：1 是，0 否；默认为 1。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_voucher: Option<u64>,
    /// 标签，生成证书打标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tags>>,
}

/// `CreateCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49427>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCertificateResponse {
    /// 证书 ID 列表。示例值：`["gf16kv3A"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub certificate_ids: Vec<String>,
    /// 订单号列表。示例值：`["20200923877000003022941"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deal_ids: Vec<String>,
    /// 资源 ID 列表。示例值：`["202603051034VOZX2CMB"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resource_ids: Vec<String>,
}

/// `DeleteCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41675>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteCertificateRequest {
    /// 证书 ID。示例值：`qwrqwr1`
    #[builder(into)]
    pub certificate_id: String,
    /// 删除时是否检查证书关联了云资源。默认不检查。如选择检查删除将变成异步，接口会返回异步任务 ID。需使用 DescribeDeleteCertificatesTaskResult 接口查询删除是否成功。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_check_resource: Option<bool>,
}

/// `DeleteCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41675>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteCertificateResponse {
    /// 删除结果（true：删除成功，false：删除失败）。示例值：`true`
    pub delete_result: Option<bool>,
    /// 异步删除的任务 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`12566`
    pub task_id: Option<String>,
}

/// `DeployCertificateInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91667>
///
/// 当 `ResourceType` 为 `clb`、`waf`、`apigateway`、`cos`、`lighthouse`、`tke`、`tse`、`tcb`、`mqtt` 时，公共参数 Region 必传。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeployCertificateInstanceRequest {
    /// 待部署的证书 ID。示例值：`FvuXExOA`
    #[builder(into)]
    pub certificate_id: String,
    /// 证书部署的实例列表。示例值：`["lb-bid2fs4g|lbl-1c6rp5eo"]`
    #[builder(into)]
    pub instance_id_list: Vec<String>,
    /// 证书部署云资源支持的云资源类型，不传则默认部署 clb。示例值：`clb`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_type: Option<String>,
    /// 部署云资源状态。云直播：-1 域名未关联证书；1 域名 https 已开启；0 域名 https 已关闭。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，默认缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
}

/// `DeployCertificateInstanceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91667>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployCertificateInstanceResponse {
    /// 云资源部署任务 ID。示例值：`773682`
    pub deploy_record_id: Option<u64>,
    /// 部署任务创建状态；1 表示创建成功；0 表示当前存在部署中的任务，未创建新的部署任务；返回值 DeployRecordId 为部署中的任务 ID。示例值：`1`
    pub deploy_status: Option<u64>,
}

/// `DeployCertificateRecordRetryRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91666>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeployCertificateRecordRetryRequest {
    /// 待重试部署记录 ID，通过 DeployCertificateInstance 获得。示例值：`83838`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_record_id: Option<u64>,
    /// 待重试部署记录详情 ID，通过 DescribeHostDeployRecordDetail 获得。示例值：`848822`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_record_detail_id: Option<u64>,
}

/// `DeployCertificateRecordRollbackRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91665>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeployCertificateRecordRollbackRequest {
    /// 待回滚部署记录 ID，就是通过 DeployCertificateInstance 返回的 DeployRecordId。示例值：`7474`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_record_id: Option<u64>,
}

/// `DeployCertificateRecordRollbackResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91665>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployCertificateRecordRollbackResponse {
    /// 回滚部署记录 ID。示例值：`773637`
    pub deploy_record_id: Option<u64>,
}

/// `DescribeCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41674>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCertificateRequest {
    /// 证书 ID。示例值：`heysh**hh`
    #[builder(into)]
    pub certificate_id: String,
}

/// `DescribeCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41674>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCertificateResponse {
    /// 用户 UIN。注意：此字段可能返回 null，表示取不到有效值。示例值：`278389292`
    pub owner_uin: Option<String>,
    /// 项目 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`7388392`
    pub project_id: Option<String>,
    /// 证书来源。注意：此字段可能返回 null，表示取不到有效值。示例值：`upload`
    pub from: Option<String>,
    /// 证书类型：CA = 客户端证书，SVR = 服务器证书。注意：此字段可能返回 null，表示取不到有效值。示例值：`CA`
    pub certificate_type: Option<String>,
    /// 证书套餐类型。注意：此字段可能返回 null，表示取不到有效值。
    pub package_type: Option<String>,
    /// 证书产品名称。注意：此字段可能返回 null，表示取不到有效值。示例值：`TrustAsia C1 DV Free`
    pub product_zh_name: Option<String>,
    /// 域名。注意：此字段可能返回 null，表示取不到有效值。示例值：`www.**.com`
    pub domain: Option<String>,
    /// 备注名称。注意：此字段可能返回 null，表示取不到有效值。示例值：`hello`
    pub alias: Option<String>,
    /// 证书状态。注意：此字段可能返回 null，表示取不到有效值。示例值：`0`
    pub status: Option<u64>,
    /// 状态信息。注意：此字段可能返回 null，表示取不到有效值。
    pub status_msg: Option<String>,
    /// 验证类型。注意：此字段可能返回 null，表示取不到有效值。示例值：`DNS_AUTO`
    pub verify_type: Option<String>,
    /// 漏洞扫描状态。注意：此字段可能返回 null，表示取不到有效值。示例值：`INACTIVE`
    pub vulnerability_status: Option<String>,
    /// 证书生效时间。时区为 GMT+8:00。注意：此字段可能返回 null，表示取不到有效值。示例值：`2024-11-27 08:00:00`
    pub cert_begin_time: Option<String>,
    /// 证书失效时间。时区为 GMT+8:00。注意：此字段可能返回 null，表示取不到有效值。示例值：`2025-02-26 07:59:59`
    pub cert_end_time: Option<String>,
    /// 证书有效期：单位(月)。注意：此字段可能返回 null，表示取不到有效值。示例值：`3`
    pub validity_period: Option<String>,
    /// 申请时间。时区为 GMT+8:00。注意：此字段可能返回 null，表示取不到有效值。示例值：`2024-11-27 17:44:36`
    pub insert_time: Option<String>,
    /// 订单 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`HyJ4b85G_mZOLxSuw`
    pub order_id: Option<String>,
    /// 证书扩展信息。注意：此字段可能返回 null，表示取不到有效值。
    pub certificate_extra: Option<CertificateExtra>,
    /// DV 认证信息。注意：此字段可能返回 null，表示取不到有效值。
    pub dv_auth_detail: Option<DvAuthDetail>,
    /// 漏洞扫描评估报告。注意：此字段可能返回 null，表示取不到有效值。示例值：`no problem`
    pub vulnerability_report: Option<String>,
    /// 证书 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`heysh**he`
    pub certificate_id: Option<String>,
    /// 证书类型名称。注意：此字段可能返回 null，表示取不到有效值。示例值：`TrustAsia C1 DV Free`
    pub package_type_name: Option<String>,
    /// 状态描述。注意：此字段可能返回 null，表示取不到有效值。示例值：`已颁发`
    pub status_name: Option<String>,
    /// 证书包含的多个域名（包含主域名）。注意：此字段可能返回 null，表示取不到有效值。示例值：`["www.****.online"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_alt_name: Vec<String>,
    /// 是否为 VIP 客户。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub is_vip: Option<bool>,
    /// 是否为泛域名证书。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub is_wildcard: Option<bool>,
    /// 是否为 DV 版证书。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub is_dv: Option<bool>,
    /// 是否启用了漏洞扫描功能。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub is_vulnerability: Option<bool>,
    /// 是否可重颁发证书。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub renew_able: Option<bool>,
    /// 提交的资料信息。注意：此字段可能返回 null，表示取不到有效值。
    pub submitted_data: Option<SubmittedData>,
    /// 是否可部署。注意：此字段可能返回 null，表示取不到有效值。示例值：`true`
    pub deployable: Option<bool>,
    /// 标签列表。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tags>,
    /// CA 证书的所有加密方式。仅证书类型 CertificateType 为 CA 有效。注意：此字段可能返回 null，表示取不到有效值。示例值：`["RSA"]`
    #[serde(
        rename = "CAEncryptAlgorithms",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ca_encrypt_algorithms: Vec<String>,
    /// CA 证书的所有通用名称。仅证书类型 CertificateType 为 CA 有效。注意：此字段可能返回 null，表示取不到有效值。示例值：`["TrustAsia C1 DV Free"]`
    #[serde(
        rename = "CACommonNames",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ca_common_names: Vec<String>,
    /// CA 证书所有的到期时间。仅证书类型 CertificateType 为 CA 有效，时区为 GMT+8:00。注意：此字段可能返回 null，表示取不到有效值。示例值：`["2024-11-27 17:44:36"]`
    #[serde(
        rename = "CAEndTimes",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ca_end_times: Vec<String>,
    /// DV 证书吊销验证值。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dv_revoke_auth_detail: Vec<DvAuths>,
    /// 是否可重新提交。默认值：false。示例值：`false`
    pub resubmit_able: Option<bool>,
}

/// `DescribeCertificateOperateLogsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41672>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCertificateOperateLogsRequest {
    /// 偏移量，默认为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 请求日志数量，默认为 20，最大值为 1000，如超过 1000 按照 1000 处理。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 开始时间，默认 15 天前。示例值：`2024-11-27 00:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub start_time: Option<String>,
    /// 结束时间，默认现在时间。示例值：`2024-12-26 23:59:59`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub end_time: Option<String>,
}

/// `DescribeCertificateOperateLogsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41672>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCertificateOperateLogsResponse {
    /// 当前查询条件日志总数。示例值：`10`
    pub all_total: Option<u64>,
    /// 本次请求返回的日志数量。示例值：`10`
    pub total_count: Option<u64>,
    /// 证书操作日志列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub operate_logs: Vec<OperationLog>,
}

/// `DescribeDeployedResourcesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/62674>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDeployedResourcesRequest {
    /// 证书 ID。示例值：`["hehysh"]`
    #[builder(into)]
    pub certificate_ids: Vec<String>,
    /// 资源类型: clb、cdn、live、vod、waf、antiddos、teo。示例值：`clb`
    #[builder(into)]
    pub resource_type: String,
}

/// `DescribeDeployedResourcesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/62674>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDeployedResourcesResponse {
    /// 资源详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deployed_resources: Vec<DeployedResources>,
}

/// `DescribeDownloadCertificateUrlRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/106083>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDownloadCertificateUrlRequest {
    /// 证书 ID。示例值：`s2dyw1`
    #[builder(into)]
    pub certificate_id: String,
    /// 下载的服务类型: nginx、tomcat、apache、iis、jks、other、root，不传则默认下载 nginx 格式。示例值：`nginx`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_type: Option<String>,
}

/// `DescribeDownloadCertificateUrlResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/106083>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDownloadCertificateUrlResponse {
    /// 下载链接。示例值：`https://xxxxx.zip`
    pub download_certificate_url: Option<String>,
    /// 下载文件的名称。示例值：`xxx.com_nginx.zip`
    pub download_filename: Option<String>,
}

/// `DescribeHostClbInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91662>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostClbInstanceListRequest {
    /// 分页偏移量，从 0 开始。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 待部署的证书 ID。示例值：`heys**hhs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 是否异步缓存，0 表示否，1 表示是。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub async_cache: Option<u64>,
    /// 原证书 ID。示例值：`hhehs**hh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
}

/// `DescribeHostClbInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91662>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostClbInstanceListResponse {
    /// 总数，取不到值返回 0。示例值：`10`
    pub total_count: Option<u64>,
    /// CLB 实例监听器列表，取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<ClbInstanceDetail>,
    /// 异步刷新总数，取不到值返回 0。示例值：`10`
    pub async_total_num: Option<u64>,
    /// 异步刷新当前执行数，取不到值返回 0。示例值：`10`
    pub async_offset: Option<u64>,
    /// 当前缓存读取时间，取不到值返回空。示例值：`10`
    pub async_cache_time: Option<String>,
}

/// `DescribeHostCosInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91661>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostCosInstanceListRequest {
    /// 待部署的证书 ID。示例值：`heysy**hsj`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 部署资源类型 cos。示例值：`cos`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_type: Option<String>,
    /// 原证书 ID。示例值：`heys**hhj`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
    /// 分页偏移量，从 0 开始。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 是否异步，0 表示否，1 表示是。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub async_cache: Option<u64>,
}

/// `DescribeHostCosInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91661>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostCosInstanceListResponse {
    /// COS 实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<CosInstanceDetail>,
    /// 总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 异步刷新总数。示例值：`10`
    pub async_total_num: Option<u64>,
    /// 异步刷新当前执行数。示例值：`10`
    pub async_offset: Option<u64>,
    /// 当前缓存读取时间。示例值：`10`
    pub async_cache_time: Option<String>,
}

/// `DescribeHostDeployRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91659>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostDeployRecordRequest {
    /// 待部署的证书 ID。示例值：`heh**hs`
    #[builder(into)]
    pub certificate_id: String,
    /// 分页偏移量，从 0 开始。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 支持的资源类型如下，clb、cdn、ddos、waf、apigateway、teo、tke、cos、lighthouse、vod、tcb、tse、live。示例值：`clb`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_type: Option<String>,
}

/// `DescribeHostDeployRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91659>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostDeployRecordResponse {
    /// 总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 证书部署记录列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deploy_record_list: Vec<DeployRecordInfo>,
}

/// `DescribeHostDeployRecordDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91658>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostDeployRecordDetailRequest {
    /// 部署记录 ID，通过调用 DeployCertificateInstance 接口返回的记录 ID，或者通过 DeployCertificateRecordRollback 回滚接口返回的记录 ID。示例值：`17993`
    #[builder(into)]
    pub deploy_record_id: String,
    /// 分页偏移量，从 0 开始。默认为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。最大值为 200。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

/// `DescribeHostDeployRecordDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91658>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostDeployRecordDetailResponse {
    /// 部署记录总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 证书部署记录列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deploy_record_detail_list: Vec<DeployRecordDetail>,
    /// 成功总数。示例值：`10`
    pub success_total_count: Option<u64>,
    /// 失败总数。示例值：`0`
    pub failed_total_count: Option<u64>,
    /// 部署中总数。示例值：`0`
    pub running_total_count: Option<u64>,
    /// 待部署总数。示例值：`0`
    pub pending_total_count: Option<u64>,
}

/// `DescribeHostLighthouseInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91657>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostLighthouseInstanceListRequest {
    /// 待部署的证书 ID。示例值：`ejuh**hj`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
}

/// `DescribeHostLighthouseInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91657>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostLighthouseInstanceListResponse {
    /// Lighthouse 实例列表，如取不到返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<LighthouseInstanceDetail>,
    /// 总数，如取不到返回 0。示例值：`10`
    pub total_count: Option<u64>,
}

/// `DescribeHostUpdateRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91653>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostUpdateRecordRequest {
    /// 分页偏移量，从 0 开始。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 新证书 ID。示例值：`heys**hehs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 原证书 ID。示例值：`egts**hehsy`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
}

/// `DescribeHostUpdateRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91653>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostUpdateRecordResponse {
    /// 总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 证书部署记录列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deploy_record_list: Vec<UpdateRecordInfo>,
}

/// `DescribeHostUploadUpdateRecordRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/120057>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostUploadUpdateRecordRequest {
    /// 分页偏移量，从 0 开始。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 原证书 ID。示例值：`egts**hehsy`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
}

/// `DescribeHostUploadUpdateRecordResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/120057>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostUploadUpdateRecordResponse {
    /// 总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 证书部署记录列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deploy_record_list: Vec<UploadUpdateRecordInfo>,
}

/// `DescribeHostUpdateRecordDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91652>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostUpdateRecordDetailRequest {
    /// 部署记录 ID，通过调用 UpdateCertificateInstance 接口返回的记录 ID，或者通过 UpdateCertificateRecordRollback 回滚接口返回的记录 ID。示例值：`177999`
    #[builder(into)]
    pub deploy_record_id: String,
    /// 每页数量，默认 10。最大值为 200。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<String>,
    /// 分页偏移量，从 0 开始。默认为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<String>,
}

/// `DescribeHostUpdateRecordDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91652>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostUpdateRecordDetailResponse {
    /// 总数，如果取不到返回 0。示例值：`1`
    pub total_count: Option<u64>,
    /// 证书部署记录列表，如果取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_detail_list: Vec<UpdateRecordDetails>,
    /// 成功总数，如果取不到返回 0。示例值：`1`
    pub success_total_count: Option<u64>,
    /// 失败总数，如果取不到返回 0。示例值：`0`
    pub failed_total_count: Option<u64>,
    /// 部署中总数，如果取不到返回 0。示例值：`0`
    pub running_total_count: Option<u64>,
    /// 待部署总数。示例值：`0`
    pub pending_total_count: Option<u64>,
}

/// `DownloadCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41670>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DownloadCertificateRequest {
    /// 证书 ID。示例值：`hehs**jjsj`
    #[builder(into)]
    pub certificate_id: String,
}

/// `DownloadCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41670>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DownloadCertificateResponse {
    /// ZIP base64 编码内容，base64 解码后可保存为 ZIP 文件。示例值：`hdejcjueujake**hdhhs`
    pub content: Option<String>,
    /// MIME 类型：application/zip = ZIP 压缩文件。示例值：`application/zip`
    pub content_type: Option<String>,
}

/// `ModifyCertificateAliasRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41669>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCertificateAliasRequest {
    /// 证书 ID。示例值：`abcb1234`
    #[builder(into)]
    pub certificate_id: String,
    /// 备注名称。示例值：`others`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias: Option<String>,
}

/// `ModifyCertificateAliasResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41669>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyCertificateAliasResponse {
    /// 修改成功的证书 ID。示例值：`abcb1234`
    pub certificate_id: Option<String>,
}

/// `ModifyCertificateProjectRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41668>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCertificateProjectRequest {
    /// 需要修改所属项目的证书 ID 集合，最多 100 个证书。示例值：`["he**heys"]`
    #[builder(into)]
    pub certificate_id_list: Vec<String>,
    /// 项目 ID。示例值：`10778`
    pub project_id: u64,
}

/// `ModifyCertificateProjectResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41668>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyCertificateProjectResponse {
    /// 修改所属项目成功的证书集合。示例值：`["he**heys"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub success_certificates: Vec<String>,
    /// 修改所属项目失败的证书集合。示例值：`["he**hhys"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub fail_certificates: Vec<String>,
}

/// `ModifyCertificateResubmitRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/98527>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCertificateResubmitRequest {
    /// 证书 ID。示例值：`heys**sjd`
    #[builder(into)]
    pub certificate_id: String,
}

/// `ModifyCertificateResubmitResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/98527>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyCertificateResubmitResponse {
    /// 证书 ID。示例值：`hwys**hhs`
    pub certificate_id: Option<String>,
}

/// `ModifyCertificatesExpiringNotificationSwitchRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/82277>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCertificatesExpiringNotificationSwitchRequest {
    /// 证书 ID 列表。最多 50 个。示例值：`["heh***js"]`
    #[builder(into)]
    pub certificate_ids: Vec<String>,
    /// 0: 不忽略通知。1: 忽略通知。示例值：`0`
    pub switch_status: u64,
}

/// `ModifyCertificatesExpiringNotificationSwitchResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/82277>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyCertificatesExpiringNotificationSwitchResponse {
    /// 证书 ID 列表。示例值：`["heysh**hejs"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub certificate_ids: Vec<String>,
}

/// `ReplaceCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41667>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReplaceCertificateRequest {
    /// 证书 ID。示例值：`heysh**heh`
    #[builder(into)]
    pub certificate_id: String,
    /// 验证类型：DNS_AUTO = 自动 DNS 验证（仅支持在腾讯云解析且解析状态正常的域名使用该验证类型），DNS = 手动 DNS 验证，FILE = 文件验证。示例值：`DNS`
    #[builder(into)]
    pub valid_type: String,
    /// 类型，默认 original。可选项：original = 原证书 CSR，upload = 手动上传，online = 在线生成。示例值：`Upload`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr_type: Option<String>,
    /// CSR 内容，手动上传的时候需要。示例值：`-----BEGIN CERTIFICATE REQUEST-----`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr_content: Option<String>,
    /// KEY 密码。官方字段名为 `CsrkeyPassword`。敏感字段，受 [`SecretString`] 保护。示例值：`password`
    #[serde(
        rename = "CsrkeyPassword",
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub csrkey_password: Option<SecretString>,
    /// 重颁发原因。示例值：`不想要了`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reason: Option<String>,
    /// CSR 加密方式，可选：RSA、ECC、SM2（CsrType 为 Online 才可选），默认为 RSA。示例值：`RSA`
    #[serde(rename = "CertCSREncryptAlgo", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cert_csr_encrypt_algo: Option<String>,
    /// CSR 加密参数。CsrEncryptAlgo 为 RSA 时，可选 2048、4096 等默认为 2048；CsrEncryptAlgo 为 ECC 时，可选 prime256v1、secp384r1 等，默认为 prime256v1。示例值：`2048`
    #[serde(
        rename = "CertCSRKeyParameter",
        skip_serializing_if = "Option::is_none"
    )]
    #[builder(into)]
    pub cert_csr_key_parameter: Option<String>,
    /// 签名算法。示例值：`SHA256`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sign_algo: Option<String>,
    /// 是否使用交叉根证书，默认为 true。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_cross_sign_root: Option<bool>,
}

/// `ReplaceCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41667>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReplaceCertificateResponse {
    /// 证书 ID。示例值：`het**hehs`
    pub certificate_id: Option<String>,
}

/// `RevokeCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49426>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RevokeCertificateRequest {
    /// 证书 ID。示例值：`hey**hes`
    #[builder(into)]
    pub certificate_id: String,
    /// 吊销证书原因。示例值：`不想要了`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub reason: Option<String>,
}

/// `RevokeCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49426>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RevokeCertificateResponse {
    /// 吊销证书域名验证信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub revoke_domain_validate_auths: Vec<RevokeDomainValidateAuths>,
}

/// `SubmitCertificateInformationRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41666>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SubmitCertificateInformationRequest {
    /// 待提交资料的付费证书 ID。示例值：`LqQxgqUe`
    #[builder(into)]
    pub certificate_id: String,
    /// 此字段必传。CSR 生成方式，取值为：online：腾讯云提交的填写的参数信息生成 CSR 和私钥，并由腾讯云加密存储；parse：自行生成 CSR 和私钥，并通过上传 CSR 申请证书。示例值：`online`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr_type: Option<String>,
    /// 上传的 CSR 内容。若 CsrType 为 parse，则此字段必传。示例值：`-----BEGIN CERTIFICATE REQUEST-----`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr_content: Option<String>,
    /// 证书绑定的通用名称，若是上传的 CSR，则该域名需与 CSR 解析的通用名称一致。示例值：`tencent.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_domain: Option<String>,
    /// 证书绑定的其他域名，单域名、泛域名证书无需提供。多域名、多泛域名必填。示例值：`["www.tencent.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_list: Option<Vec<String>>,
    /// 私钥密码，目前仅使用在生成 jks、pfx 格式证书时密码；其他格式私钥证书未加密。敏感字段，受 [`SecretString`] 保护。示例值：`1234aaa5678`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub key_password: Option<SecretString>,
    /// 字段必传，公司名称。示例值：`Tencent`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub organization_name: Option<String>,
    /// 字段必传，部门名称。示例值：`IT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub organization_division: Option<String>,
    /// 字段必传，公司详细地址。示例值：`Shenzhen`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub organization_address: Option<String>,
    /// 字段必传，国家名称，传 CN 即可。示例值：`China`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub organization_country: Option<String>,
    /// 字段必传，公司所在城市。示例值：`Shenzhen`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub organization_city: Option<String>,
    /// 字段必传，公司所在省份。示例值：`Guangdong`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub organization_region: Option<String>,
    /// 公司邮编。示例值：`137000`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub postal_code: Option<String>,
    /// 字段必传，公司座机区号。示例值：`021`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub phone_area_code: Option<String>,
    /// 字段必传，公司座机号码。示例值：`1382344`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub phone_number: Option<String>,
    /// 证书验证方式。验证类型：DNS_AUTO、DNS、FILE。示例值：`DNS`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub verify_type: Option<String>,
    /// 字段必传，管理人名。示例值：`Luke`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_first_name: Option<String>,
    /// 字段必传，管理人姓。示例值：`SKy`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_last_name: Option<String>,
    /// 字段必传，管理人手机号码。示例值：`183****663`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_phone_num: Option<String>,
    /// 字段必传，管理人邮箱地址。示例值：`hhhy@qq.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_email: Option<String>,
    /// 字段必传，管理人职位。示例值：`IT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_position: Option<String>,
    /// 字段必传，联系人名。示例值：`Luke`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contact_first_name: Option<String>,
    /// 字段必传，联系人姓。示例值：`SKy`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contact_last_name: Option<String>,
    /// 字段必传，联系人邮箱地址。示例值：`hhhy@qq.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contact_email: Option<String>,
    /// 字段必传，联系人手机号码。示例值：`183****663`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contact_number: Option<String>,
    /// 字段必传，联系人职位。示例值：`IT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contact_position: Option<String>,
    /// 是否 DV 证书。默认 false。示例值：`false`
    #[serde(rename = "IsDV", skip_serializing_if = "Option::is_none")]
    pub is_dv: Option<bool>,
}

/// `SubmitCertificateInformationResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41666>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubmitCertificateInformationResponse {
    /// 证书 ID。示例值：`LqQxgqUe`
    pub certificate_id: Option<String>,
}

/// `UpdateCertificateInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91649>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateCertificateInstanceRequest {
    /// 一键更新的旧证书 ID。通过查询该证书 ID 绑定的云资源，然后使用新证书对这些云资源进行更新。示例值：`hey**shje`
    #[builder(into)]
    pub old_certificate_id: String,
    /// 需要部署的资源类型，参数值可选（小写）：clb、cdn、waf、live、ddos、teo、apigateway、vod、tke、tcb、tse、cos、mqtt、scf、tdmq、gaap。示例值：`["clb","tke"]`
    #[builder(into)]
    pub resource_types: Vec<String>,
    /// 一键更新的新证书 ID。不传该参数，则公钥证书和私钥证书必传。示例值：`hey**shje`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 云资源需要部署的地域列表，支持地域的云资源类型必传，取值：clb、tke、apigateway、waf、tcb、tse、cos、mqtt、scf、tdmq。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_types_regions: Option<Vec<ResourceTypeRegions>>,
    /// 公钥证书，若上传公钥证书，那么私钥证书必传。则 CertificateId 不用传。示例值：`-----BEGIN CERTIFICATE----****`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_public_key: Option<String>,
    /// 私钥证书，若上传私钥证书，那么公钥证书必传；则 CertificateId 不用传。敏感字段，受 [`SecretString`] 保护。示例值：`-----BEGIN RSA PRIVATE KEY----***`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub certificate_private_key: Option<SecretString>,
    /// 旧证书是否忽略到期提醒 0: 不忽略通知。1: 忽略通知，忽略 OldCertificateId 到期提醒。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiring_notification_switch: Option<u64>,
    /// 相同的证书是否允许重复上传，若选择上传公钥私钥证书，则可以配置该参数。若存在相同重复证书，则更新任务会失败。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeatable: Option<bool>,
    /// 是否允许下载，若选择上传公私钥证书，则可以配置该参数。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_download: Option<bool>,
    /// 标签列表，若选择上传公私钥证书，则可以配置该参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tags>>,
    /// 项目 ID，若选择上传公私钥证书，则可以配置该参数。示例值：`1788`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
}

/// `UpdateCertificateInstanceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91649>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateCertificateInstanceResponse {
    /// 云资源更新任务 ID，DeployRecordId 为 0 表示任务进行中，重复请求这个接口，当返回 DeployRecordId 大于 0 则表示任务创建成功。未创建成功则会抛出异常。示例值：`17636`
    pub deploy_record_id: Option<u64>,
    /// 更新任务创建状态；1 表示创建成功；0 表示当前存在更新中的任务，未创建新的更新任务；返回值 DeployRecordId 为更新中的任务 ID。示例值：`1`
    pub deploy_status: Option<u64>,
    /// 更新异步创建任务进度详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub update_sync_progress: Vec<UpdateSyncProgress>,
}

/// `UploadUpdateCertificateInstanceRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/119791>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UploadUpdateCertificateInstanceRequest {
    /// 一键更新的旧证书 ID。通过查询该证书 ID 绑定的云资源，然后使用新证书对这些云资源进行更新。示例值：`hey**shje`
    #[builder(into)]
    pub old_certificate_id: String,
    /// 需要部署的资源类型，参数值可选（小写）：clb。示例值：`["clb"]`
    #[builder(into)]
    pub resource_types: Vec<String>,
    /// 公钥证书。示例值：`-----BEGIN CERTIFICATE----****`
    #[builder(into)]
    pub certificate_public_key: String,
    /// 私钥证书。敏感字段，受 [`SecretString`] 保护。示例值：`-----BEGIN RSA PRIVATE KEY----***`
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    #[builder(into)]
    pub certificate_private_key: SecretString,
    /// 云资源需要部署的地域列表，支持地域的云资源类型必传，取值：clb。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_types_regions: Option<Vec<ResourceTypeRegions>>,
    /// 证书 ID。示例值：`7rte352h`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
}

/// `UploadUpdateCertificateInstanceResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/119791>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UploadUpdateCertificateInstanceResponse {
    /// 云资源更新任务 ID，DeployRecordId 为 0 表示任务进行中，重复请求这个接口，当返回 DeployRecordId 大于 0 则表示任务创建成功。未创建成功则会抛出异常。示例值：`17636`
    pub deploy_record_id: Option<u64>,
    /// 更新任务创建状态；1 表示创建成功；0 表示当前存在更新中的任务，未创建新的更新任务；返回值 DeployRecordId 为更新中的任务 ID。示例值：`1`
    pub deploy_status: Option<u64>,
    /// 更新异步创建任务进度详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub update_sync_progress: Vec<UpdateSyncProgress>,
}

/// `UpdateCertificateRecordRetryRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91648>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateCertificateRecordRetryRequest {
    /// 待重试部署记录 ID，通过 UpdateCertificateInstance 得到部署记录 ID。本参数不传的话，则 DeployRecordDetailId 必传。示例值：`748939`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_record_id: Option<u64>,
    /// 待重试部署记录详情 ID，通过 DescribeHostUpdateRecordDetail 接口获得，本参数不传的话，则 DeployRecordId 必传。示例值：`6637737`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_record_detail_id: Option<u64>,
}

/// `UploadUpdateCertificateRecordRetryRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/120055>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UploadUpdateCertificateRecordRetryRequest {
    /// 待重试部署记录 ID，通过 UpdateCertificateInstance 得到部署记录 ID。本参数不传的话，则 DeployRecordDetailId 必传。示例值：`748939`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_record_id: Option<u64>,
    /// 待重试部署记录详情 ID，通过 DescribeHostUpdateRecordDetail 接口获得，本参数不传的话，则 DeployRecordId 必传。示例值：`6637737`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_record_detail_id: Option<u64>,
}

/// `UpdateCertificateRecordRollbackRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91647>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateCertificateRecordRollbackRequest {
    /// 更新证书待回滚的记录 ID，通过 UpdateCertificateInstance 获得。示例值：`7377374`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deploy_record_id: Option<u64>,
}

/// `UpdateCertificateRecordRollbackResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91647>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateCertificateRecordRollbackResponse {
    /// 新生成的回滚部署任务的记录 ID。示例值：`778392`
    pub deploy_record_id: Option<u64>,
}

/// `UploadUpdateCertificateRecordRollbackRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/120054>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UploadUpdateCertificateRecordRollbackRequest {
    /// 更新证书待回滚的记录 ID，通过 UpdateCertificateInstance 获得。示例值：`7377374`
    pub deploy_record_id: u64,
}

/// `UploadConfirmLetterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49425>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UploadConfirmLetterRequest {
    /// 证书 ID。示例值：`7hex***j`
    #[builder(into)]
    pub certificate_id: String,
    /// base64 编码后的证书确认函文件，格式应为 jpg、jpeg、png、pdf，大小应在 1kb 与 1.4M 之间。示例值：`/9j/4AAQSkZJRgABAQAAAQABAAD`
    #[builder(into)]
    pub confirm_letter: String,
}

/// `UploadConfirmLetterResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49425>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UploadConfirmLetterResponse {
    /// 证书 ID。示例值：`7hex***j`
    pub certificate_id: Option<String>,
    /// 是否成功。示例值：`true`
    pub is_success: Option<bool>,
}

/// `UploadRevokeLetterRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49424>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UploadRevokeLetterRequest {
    /// 证书 ID。示例值：`a91hoLqi`
    #[builder(into)]
    pub certificate_id: String,
    /// base64 编码后的证书确认函文件，格式应为 jpg、jpeg、png、pdf，大小应在 1kb 与 1.4M 之间。示例值：`base64content`
    #[builder(into)]
    pub revoke_letter: String,
}

/// `UploadRevokeLetterResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49424>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UploadRevokeLetterResponse {
    /// 证书 ID。示例值：`a91hoLqi`
    pub certificate_id: Option<String>,
    /// 是否成功。示例值：`1`
    pub is_success: Option<bool>,
}

/// `CertificateInfoSubmitRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/116033>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CertificateInfoSubmitRequest {
    /// 待提交资料的付费证书 ID。示例值：`LrmeMvQr`
    #[builder(into)]
    pub cert_id: String,
    /// 此字段必传。CSR 生成方式，取值为：online：腾讯云提交的填写的参数信息生成 CSR 和私钥，并由腾讯云加密存储；parse：自行生成 CSR 和私钥，并通过上传 CSR 申请证书。示例值：`parse`
    #[builder(into)]
    pub gen_csr_type: String,
    /// 证书绑定的通用名称，若是上传的 CSR，则该域名需与 CSR 解析的通用名称一致。示例值：`tencent.com`
    #[builder(into)]
    pub cert_common_name: String,
    /// 组织信息类型，取值范围：1（个人）：仅 DV 类型证书可设置为 1；2（公司）：所有类型证书都可设置为 2。示例值：`2`
    pub company_type: u64,
    /// 公司 ID，若无满足的公司信息，则本参数传 0。示例值：`11772`
    #[builder(into)]
    pub company_id: String,
    /// 公司证件类型，取值范围：TYDMZ（统一社会信用代码）：仅 CFCA 类型证书需要使用本字段；OTHERS（其他）。示例值：`TYDMZ`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_id_type: Option<String>,
    /// 公司证件号码。示例值：`914400002111711112`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_id_number: Option<String>,
    /// 管理人证件类型，取值范围：SFZ（身份证）、HZ（护照）。仅 CFCA 类型证书需要使用本字段。示例值：`SFZ`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_id_type: Option<String>,
    /// 管理人证件号码，仅 CFCA 类型证书需要使用本字段。示例值：`110000199101011001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_id_number: Option<String>,
    /// 联系人证件类型，取值范围：SFZ（身份证）、HZ（护照）。仅 CFCA 类型证书需要使用本字段。示例值：`SFZ`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tech_id_type: Option<String>,
    /// 联系人证件号码，仅 CFCA 类型证书需要使用本字段。示例值：`110000199101011001`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tech_id_number: Option<String>,
    /// 上传的 CSR 内容。若 GenCsrType 为 parse，则此字段必传。示例值：`-----BEGIN CERTIFICATE REQUEST-----`
    #[serde(rename = "Csr", skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr: Option<String>,
    /// 证书绑定的其他域名，单域名、泛域名证书无需提供。多域名、多泛域名必填。示例值：`["test.tencent.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub dns_names: Option<Vec<String>>,
    /// 私钥密码，目前仅使用在生成 jks、pfx 格式证书时密码；其他格式私钥证书未加密。敏感字段，受 [`SecretString`] 保护。示例值：`1234aaa5678`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub key_pass: Option<SecretString>,
    /// 公司名称。若没有传 CompanyId 或者 ManagerId，则此字段必传。示例值：`腾讯云SSL证书测试`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_organization: Option<String>,
    /// 部门名称。若没有传 CompanyId 或者 ManagerId，则此字段必传。示例值：`研发部门`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_division: Option<String>,
    /// 公司详细地址。若没有传 CompanyId 或者 ManagerId，则此字段必传。示例值：`腾讯云SSL证书测试地址`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_address: Option<String>,
    /// 国家名称，如中国：CN。若没有传 CompanyId 或者 ManagerId，则此字段必传。示例值：`CN`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_country: Option<String>,
    /// 公司所在城市。若没有传 CompanyId 或者 ManagerId，则此字段必传。示例值：`北京市`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_city: Option<String>,
    /// 公司所在省份。若没有传 CompanyId 或者 ManagerId，则此字段必传。示例值：`北京市`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_region: Option<String>,
    /// 公司所属区号。若没有传 CompanyId 或者 ManagerId，则此字段必传。如：021。手机号码传 86。示例值：`010`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_phone_area: Option<String>,
    /// 公司所属号码。若没有传 CompanyId 或者 ManagerId，则此字段必传。示例值：`8423102`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub org_phone_number: Option<String>,
    /// 证书域名验证方式：DNS_AUTO、DNS、FILE。示例值：`DNS`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub verify_type: Option<String>,
    /// 管理人名。若没有传 ManagerId，则此字段必传。示例值：`宁`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_first_name: Option<String>,
    /// 管理人姓。若没有传 ManagerId，则此字段必传。示例值：`黄`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_last_name: Option<String>,
    /// 管理人手机号码。若没有传 ManagerId，则此字段必传。示例值：`13120934321`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_phone: Option<String>,
    /// 管理人邮箱地址。若没有传 ManagerId，则此字段必传。示例值：`ssl@tencent.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_email: Option<String>,
    /// 管理人职位。若没有传 ManagerId，则此字段必传。示例值：`研发`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub admin_title: Option<String>,
    /// 联系人名。若没有传 ManagerId，则此字段必传。示例值：`宁`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tech_first_name: Option<String>,
    /// 联系人姓。若没有传 ManagerId，则此字段必传。示例值：`黄`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tech_last_name: Option<String>,
    /// 联系人邮箱地址。CompanyType 为 1 时，此字段必传。示例值：`ssl@tencent.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub contact_email: Option<String>,
    /// 是否开启自动续费：0，不开启；1，开启；默认为 0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_renew_flag: Option<u64>,
    /// 密钥对参数，RSA 支持 2048、4096。ECC 仅支持 prime256v1。当 CSR 生成方式为 online 的时候，此参数必填。示例值：`2048`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr_key_parameter: Option<String>,
    /// 加密算法，取值为 ECC、RSA，默认为 RSA。当 CSR 生成方式为 online 的时候，此参数必填。示例值：`RSA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub csr_encrypt_algo: Option<String>,
    /// 管理人 ID，若无满足的管理人信息，则本参数传 0。示例值：`12895`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub manager_id: Option<String>,
    /// 联系人电话。若没有传 ManagerId，则此字段必传。示例值：`13120934321`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tech_phone: Option<String>,
    /// 联系人邮箱。示例值：`ssl@tencent.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tech_email: Option<String>,
    /// 联系人职位。若没有传 ManagerId，则此字段必传。示例值：`研发`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tech_title: Option<String>,
    /// 证书类型。示例值：`81`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<u64>,
    /// 只针对 Dnspod 系列证书有效，ca 机构类型可为 sectigo 和 digicert。示例值：`sectigo`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ca_type: Option<String>,
    /// 签名算法。示例值：`SHA256`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub sign_algo: Option<String>,
    /// 是否使用交叉根证书。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_cross_sign_root: Option<bool>,
}

/// `CertificateOrderSubmitRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/116032>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CertificateOrderSubmitRequest {
    /// 待提交资料的付费证书 ID。示例值：`Lr1eMvQr`
    #[builder(into)]
    pub cert_id: String,
    /// 是否删除自动 DNS 验证值：0，不删除；1，删除；默认不删除。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_dns_auto_record: Option<u64>,
    /// 证书域名验证方式：DNS_AUTO、DNS、FILE。示例值：`DNS`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub verify_type: Option<String>,
}

/// `CertificateOrderSubmitResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/116032>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CertificateOrderSubmitResponse {
    /// CA 机构侧订单号。示例值：`rcMcFK7a_b0iMMEH4`
    pub order_id: Option<String>,
    /// 证书状态。示例值：`0`
    pub status: Option<u64>,
    /// 是否预审核。示例值：`0`
    pub is_audited: Option<bool>,
}

/// `CheckCertificateChainRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49323>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckCertificateChainRequest {
    /// 待检查的证书链。示例值：`hehys**hsh`
    #[builder(into)]
    pub certificate_chain: String,
}

/// `CheckCertificateChainResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/49323>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckCertificateChainResponse {
    /// true 为通过检查，false 为未通过检查。示例值：`true`
    pub is_valid: Option<bool>,
    /// true 为可信 CA，false 为不可信 CA。示例值：`true`
    #[serde(rename = "IsTrustedCA")]
    pub is_trusted_ca: Option<bool>,
    /// 包含证书链中每一段证书的通用名称。示例值：`["qcloud.com","WoTrus DV Server CA [Run by the Issuer]"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub chains: Vec<String>,
}

/// `CreateCertificateBindResourceSyncTaskRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/97759>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCertificateBindResourceSyncTaskRequest {
    /// 证书 ID 列表，总数不能超过 100。示例值：`["heyxsh**jjs"]`
    #[builder(into)]
    pub certificate_ids: Vec<String>,
    /// 是否使用缓存，1 使用缓存，0 不使用缓存；默认为 1 使用缓存。示例值：`1`
    pub is_cache: u64,
}

/// `CreateCertificateBindResourceSyncTaskResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/97759>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCertificateBindResourceSyncTaskResponse {
    /// 证书关联云资源异步任务 ID 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cert_task_ids: Vec<CertTaskId>,
}

/// `DeleteCertificatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/107800>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteCertificatesRequest {
    /// 要删除的证书 ID。单次最多 100 个。示例值：`["jej**hh","jhshx"]`
    #[builder(into)]
    pub certificate_ids: Vec<String>,
    /// 删除时是否检查证书关联了云资源。默认不检查。如需要检查关联云资源，完成授权后且该参数传 true，删除将变成异步任务，接口会返回异步任务 ID。需搭配 DescribeDeleteCertificatesTaskResult 接口使用。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_sync: Option<bool>,
}

/// `DeleteCertificatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/107800>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteCertificatesResponse {
    /// 成功的 ID。示例值：`786263`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub success: Vec<String>,
    /// 失败的 ID 和原因。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub fail: Vec<BatchDeleteFail>,
    /// 证书 ID 和异步任务的 ID。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cert_task_ids: Vec<CertTaskId>,
}

/// `DescribeCertificateBindResourceTaskDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/97758>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCertificateBindResourceTaskDetailRequest {
    /// 任务 ID，根据 CreateCertificateBindResourceSyncTask 得到的任务 ID 查询绑定云资源结果。示例值：`178883`
    #[builder(into)]
    pub task_id: String,
    /// 每页展示数量，默认 10，最大值 100。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub limit: Option<String>,
    /// 当前偏移量，默认为 0。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<String>,
    /// 查询资源类型的结果详情，不传则查询所有。示例值：`["clb"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_types: Option<Vec<String>>,
    /// 查询地域列表的数据，clb、tke、waf、apigateway、tcb、cos、tse 支持地域查询，其他资源类型不支持。示例值：`["ap-guangzhou"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub regions: Option<Vec<String>>,
}

/// `DescribeCertificateBindResourceTaskDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/97758>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCertificateBindResourceTaskDetailResponse {
    /// 关联 clb 资源详情。
    #[serde(
        rename = "CLB",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub clb: Vec<ClbInstanceList>,
    /// 关联 cdn 资源详情。
    #[serde(
        rename = "CDN",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub cdn: Vec<CdnInstanceList>,
    /// 关联 waf 资源详情。
    #[serde(
        rename = "WAF",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub waf: Vec<WafInstanceList>,
    /// 关联 ddos 资源详情。
    #[serde(
        rename = "DDOS",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ddos: Vec<DdosInstanceList>,
    /// 关联 live 资源详情。
    #[serde(
        rename = "LIVE",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub live: Vec<LiveInstanceList>,
    /// 关联 vod 资源详情。
    #[serde(
        rename = "VOD",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub vod: Vec<VODInstanceList>,
    /// 关联 tke 资源详情。
    #[serde(
        rename = "TKE",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub tke: Vec<TkeInstanceList>,
    /// 关联 apigateway 资源详情。
    #[serde(
        rename = "APIGATEWAY",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub apigateway: Vec<ApiGatewayInstanceList>,
    /// 关联 tcb 资源详情。
    #[serde(
        rename = "TCB",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub tcb: Vec<TCBInstanceList>,
    /// 关联 teo 资源详情。
    #[serde(
        rename = "TEO",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub teo: Vec<TeoInstanceList>,
    /// 关联云资源异步查询结果：0 表示查询中，1 表示查询成功。2 表示查询异常。示例值：`0`
    pub status: Option<u64>,
    /// 当前结果缓存时间。示例值：`2018-09-08 20:00:00`
    pub cache_time: Option<String>,
    /// 关联 tse 资源详情。
    #[serde(
        rename = "TSE",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub tse: Vec<TSEInstanceList>,
    /// 关联的 COS 资源详情。
    #[serde(
        rename = "COS",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub cos: Vec<COSInstanceList>,
    /// 关联的 TDMQ - Rabbit 资源详情。
    #[serde(
        rename = "TDMQ",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub tdmq: Vec<TDMQInstanceList>,
    /// 关联的 MQTT 资源详情。
    #[serde(
        rename = "MQTT",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub mqtt: Vec<MQTTInstanceList>,
    /// 关联的 GAAP 资源详情。
    #[serde(
        rename = "GAAP",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub gaap: Vec<GAAPInstanceList>,
    /// 关联的 SCF 资源详情。
    #[serde(
        rename = "SCF",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub scf: Vec<SCFInstanceList>,
}

/// `DescribeCertificateBindResourceTaskResultRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/97757>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCertificateBindResourceTaskResultRequest {
    /// 任务 ID，根据 CreateCertificateBindResourceSyncTask 得到的任务 ID 查询绑定云资源结果，最大支持 100 个。示例值：`["1783883"]`
    #[builder(into)]
    pub task_ids: Vec<String>,
}

/// `DescribeCertificateBindResourceTaskResultResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/97757>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCertificateBindResourceTaskResultResponse {
    /// 异步任务绑定关联云资源结果列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub sync_task_bind_resource_result: Vec<SyncTaskBindResourceResult>,
}

/// `DescribeDeleteCertificatesTaskResultRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/105464>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDeleteCertificatesTaskResultRequest {
    /// DeleteCertificates 接口返回的任务 ID，最大支持 100 个。示例值：`["19999","18888"]`
    #[builder(into)]
    pub task_ids: Vec<String>,
}

/// `DescribeDeleteCertificatesTaskResultResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/105464>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDeleteCertificatesTaskResultResponse {
    /// 批量删除证书异步任务结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub delete_task_result: Vec<DeleteTaskResult>,
}

/// `DescribeCertificateDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41673>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCertificateDetailRequest {
    /// 证书 ID。示例值：`heysh**he`
    #[builder(into)]
    pub certificate_id: String,
}

/// `DescribeCertificateDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41673>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCertificateDetailResponse {
    /// 证书所属用户主账号 UIN。示例值：`818****6472`
    pub owner_uin: Option<String>,
    /// 项目 ID。示例值：`0`
    pub project_id: Option<String>,
    /// 证书来源。示例值：`trustasia`
    pub from: Option<String>,
    /// 证书类型：CA = 客户端证书，SVR = 服务器证书。示例值：`SVR`
    pub certificate_type: Option<String>,
    /// 证书套餐类型。
    pub package_type: Option<String>,
    /// 证书产品名称。示例值：`TrustAsia C1 DV Free`
    pub product_zh_name: Option<String>,
    /// 证书绑定通用名称域名。示例值：`nin*ang.online`
    pub domain: Option<String>,
    /// 备注名称。示例值：`helllo`
    pub alias: Option<String>,
    /// 证书状态。示例值：`0`
    pub status: Option<u64>,
    /// 状态信息。
    pub status_msg: Option<String>,
    /// 验证类型：DNS_AUTO = 自动 DNS 验证，DNS = 手动 DNS 验证，FILE = 文件验证，EMAIL = 邮件验证。注意：此字段可能返回 null，表示取不到有效值。示例值：`DNS`
    pub verify_type: Option<String>,
    /// 漏洞扫描状态。示例值：`INACTIVE`
    pub vulnerability_status: Option<String>,
    /// 证书生效时间。时区为 GMT+8:00。注意：此字段可能返回 null，表示取不到有效值。示例值：`2024-12-03 08:00:00`
    pub cert_begin_time: Option<String>,
    /// 证书失效时间。时区为 GMT+8:00。注意：此字段可能返回 null，表示取不到有效值。示例值：`2025-01-03 07:59:59`
    pub cert_end_time: Option<String>,
    /// 证书有效期：单位（月）。示例值：`3`
    pub validity_period: Option<String>,
    /// 证书申请时间。时区为 GMT+8:00。示例值：`2024-12-03 19:38:47`
    pub insert_time: Option<String>,
    /// CA 订单 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`hehys****jsj`
    pub order_id: Option<String>,
    /// 证书扩展信息。
    pub certificate_extra: Option<CertificateExtra>,
    /// 私钥证书，国密证书则为签名证书中的私钥证书。注意：此字段可能返回 null，表示取不到有效值。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub certificate_private_key: Option<SecretString>,
    /// 公钥证书，国密则为签名证书中的公钥证书。注意：此字段可能返回 null，表示取不到有效值。
    pub certificate_public_key: Option<String>,
    /// 证书域名验证信息。注意：此字段可能返回 null，表示取不到有效值。
    pub dv_auth_detail: Option<DvAuthDetail>,
    /// 漏洞扫描评估报告。注意：此字段可能返回 null，表示取不到有效值。示例值：`no problem`
    pub vulnerability_report: Option<String>,
    /// 证书 ID。示例值：`hehys****hhe`
    pub certificate_id: Option<String>,
    /// 证书类型名称。注意：此字段可能返回 null，表示取不到有效值。示例值：`TrustAsia C1 DV Free`
    pub type_name: Option<String>,
    /// 状态描述。示例值：`已颁发`
    pub status_name: Option<String>,
    /// 证书包含的多个域名（不包含主域名，主域名使用 Domain 字段）。示例值：`["www.ninghhuang.online"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_alt_name: Vec<String>,
    /// 是否为付费证书。示例值：`true`
    pub is_vip: Option<bool>,
    /// 是否为泛域名证书。示例值：`false`
    pub is_wildcard: Option<bool>,
    /// 是否为 DV 版证书。示例值：`true`
    pub is_dv: Option<bool>,
    /// 是否启用了漏洞扫描功能。示例值：`true`
    pub is_vulnerability: Option<bool>,
    /// 付费证书提交的资料信息。注意：此字段可能返回 null，表示取不到有效值。
    pub submitted_data: Option<SubmittedData>,
    /// 是否可续费。示例值：`true`
    pub renew_able: Option<bool>,
    /// 是否可部署。示例值：`true`
    pub deployable: Option<bool>,
    /// 关联标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tags>,
    /// 根证书。
    pub root_cert: Option<RootCertificates>,
    /// 国密加密证书公钥，仅国密证书有值。注意：此字段可能返回 null，表示取不到有效值。
    pub encrypt_cert: Option<String>,
    /// 国密加密私钥证书，仅国密证书有值。注意：此字段可能返回 null，表示取不到有效值。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub encrypt_private_key: Option<SecretString>,
    /// 签名证书 SHA1 指纹。注意：此字段可能返回 null，表示取不到有效值。示例值：`5894DA009D7B378A96D168A56B1EC4E2D8065A8D`
    pub cert_fingerprint: Option<String>,
    /// 加密证书 SHA1 指纹（国密证书特有）。注意：此字段可能返回 null，表示取不到有效值。
    pub encrypt_cert_fingerprint: Option<String>,
    /// 证书加密算法（国密证书特有）。示例值：`RSA 2048`
    pub encrypt_algorithm: Option<String>,
    /// DV 证书吊销验证值。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dv_revoke_auth_detail: Vec<DvAuths>,
    /// 证书链信息。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cert_chain_info: Vec<CertBasicInfo>,
    /// 证书域名类型，1（单域名）；2（多域名）；3（泛域名）；4（多泛域名）。示例值：`1`
    pub domain_type: Option<u64>,
    /// 证书类型，DV（域名型）；OV（企业型）；EV（增强型）。示例值：`OV`
    pub cert_type: Option<String>,
    /// 是否使用交叉根。示例值：`false`
    pub use_cross_sign_root: Option<bool>,
    /// 托管状态，0 代表托管中，5 代表资源替换中，10 代表托管完成，-1 代表未托管。示例值：`-1`
    pub hosting_status: Option<i64>,
    /// 是否可重新提交。示例值：`false`
    pub resubmit_able: Option<bool>,
}

/// `DescribeCertificatesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41671>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCertificatesRequest {
    /// 分页偏移量，从 0 开始。默认为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。最大值 1000，如超过 1000 按 1000 处理。示例值：`11`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 搜索关键词，模糊匹配证书 ID、备注名称、证书域名。示例值：`string`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub search_key: Option<String>,
    /// 证书类型：CA = 客户端证书，SVR = 服务器证书。示例值：`CA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_type: Option<String>,
    /// 项目 ID。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
    /// 默认按照证书申请时间降序；若传排序则按到期时间排序：DESC = 证书到期时间降序，ASC = 证书到期时间升序。示例值：`DESC`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expiration_sort: Option<String>,
    /// 证书状态。示例值：`[1]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_status: Option<Vec<u64>>,
    /// 是否可部署，可选值：1 = 可部署，0 = 不可部署。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployable: Option<u64>,
    /// 是否筛选上传托管的 1 筛选，0 不筛选。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload: Option<u64>,
    /// 是否筛选可续期证书 1 筛选 0 不筛选。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renew: Option<u64>,
    /// 筛选来源，upload：上传证书，buy：腾讯云证书，不传默认全部。示例值：`upload`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filter_source: Option<String>,
    /// 是否筛选国密证书。1: 筛选 0: 不筛选。示例值：`1`
    #[serde(rename = "IsSM", skip_serializing_if = "Option::is_none")]
    pub is_sm: Option<u64>,
    /// 筛选证书是否即将过期，传 1 是筛选，0 不筛选。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_expiring: Option<u64>,
    /// 是否可托管，可选值：1 = 可托管，0 = 不可托管。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostable: Option<u64>,
    /// 筛选指定标签的证书。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tags>>,
    /// 是否筛选等待签发的证书，传 1 是筛选，0 和 null 不筛选。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_pending_issue: Option<u64>,
    /// 筛选指定证书 ID 的证书，只支持有权限的证书 ID。示例值：`["FxG06njc"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub cert_ids: Option<Vec<String>>,
    /// 订阅服务 ID。示例值：`DY20257827810`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub service_id: Option<String>,
}

/// `DescribeCertificatesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41671>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCertificatesResponse {
    /// 总数量。示例值：`10`
    pub total_count: Option<u64>,
    /// 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub certificates: Vec<Certificates>,
}

/// `DescribeHostApiGatewayInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91664>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostApiGatewayInstanceListRequest {
    /// 待部署的证书 ID。示例值：`heh**jjj`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 已部署的证书 ID。示例值：`heyy**jjs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
    /// 每页数量，默认 10，最大值为 200。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 分页偏移量，默认值为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub offset: Option<String>,
}

/// `DescribeHostApiGatewayInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91664>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostApiGatewayInstanceListResponse {
    /// apiGateway 实例列表，如取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<ApiGatewayInstanceDetail>,
    /// 总数，如取不到值返回 0。示例值：`10`
    pub total_count: Option<u64>,
}

/// `DescribeHostCdnInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91663>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostCdnInstanceListRequest {
    /// 待部署的证书 ID。示例值：`heys*jj`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 原证书 ID。示例值：`hshe**jsjs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
    /// 分页偏移量，默认值为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10，最大值为 200。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 是否异步，0 表示否，1 表示是，默认为 0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub async_cache: Option<u64>,
}

/// `DescribeHostCdnInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91663>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostCdnInstanceListResponse {
    /// CDN 实例列表，如取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<CdnInstanceDetail>,
    /// CDN 域名总数，如取不到值返回 0。示例值：`10`
    pub total_count: Option<u64>,
    /// 异步刷新总数，如取不到值返回 0。示例值：`10`
    pub async_total_num: Option<u64>,
    /// 异步刷新当前执行数，如取不到值返回 0。示例值：`10`
    pub async_offset: Option<u64>,
    /// 当前缓存读取时间。示例值：`10`
    pub async_cache_time: Option<String>,
}

/// `DescribeHostDdosInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91660>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostDdosInstanceListRequest {
    /// 待部署的证书 ID。示例值：`heysy**heh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 部署资源类型 ddos。示例值：`ddos`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_type: Option<String>,
    /// 已部署的证书 ID。示例值：`heys*he`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
    /// 分页偏移量，从 0 开始。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

/// `DescribeHostDdosInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91660>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostDdosInstanceListResponse {
    /// DDOS 实例列表，取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<DdosInstanceDetail>,
    /// 总数。示例值：`10`
    pub total_count: Option<u64>,
}

/// `DescribeHostLiveInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91656>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostLiveInstanceListRequest {
    /// 待部署的证书 ID。示例值：`heys**hesh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 已部署的证书 ID。示例值：`heys**hsh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
}

/// `DescribeHostLiveInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91656>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostLiveInstanceListResponse {
    /// live 实例列表，如取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<LiveInstanceDetail>,
}

/// `DescribeHostTeoInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91655>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostTeoInstanceListRequest {
    /// 待部署的证书 ID。示例值：`hye**hsh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 已部署的证书 ID。示例值：`heys**ks`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
    /// 分页偏移量，默认值为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10，最大值为 200。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 是否异步，1 表示是，0 表示否，默认为 0。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub async_cache: Option<u64>,
}

/// `DescribeHostTeoInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91655>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostTeoInstanceListResponse {
    /// teo 实例列表，如取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<TeoInstanceDetail>,
    /// 总数。示例值：`1`
    pub total_count: Option<u64>,
}

/// `DescribeHostTkeInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91654>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostTkeInstanceListRequest {
    /// 分页偏移量，从 0 开始。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 每页数量，默认 10。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 待部署的证书 ID。示例值：`heyst**hj`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 是否异步缓存，0 表示否，1 表示是，默认为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub async_cache: Option<u64>,
    /// 原证书 ID。示例值：`ehys**heh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
}

/// `DescribeHostTkeInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91654>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostTkeInstanceListResponse {
    /// 总数，取不到值返回 0。示例值：`10`
    pub total_count: Option<u64>,
    /// tke 实例列表，取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<TkeInstanceDetail>,
    /// 异步刷新总数，取不到值返回 0。示例值：`10`
    pub async_total_num: Option<u64>,
    /// 异步刷新当前执行数，取不到值返回 0。示例值：`10`
    pub async_offset: Option<u64>,
    /// 当前缓存读取时间。示例值：`10`
    pub async_cache_time: Option<String>,
}

/// `DescribeHostVodInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91651>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostVodInstanceListRequest {
    /// 待部署的证书 ID，必填选项。示例值：`heyst**hs`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 已部署的证书 ID。示例值：`ehsy**heh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
}

/// `DescribeHostVodInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91651>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostVodInstanceListResponse {
    /// Vod 实例列表，如果取不到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<VodInstanceDetail>,
    /// 总数，如果取不到值返回 0。示例值：`10`
    pub total_count: Option<u64>,
}

/// `DescribeHostWafInstanceListRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91650>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostWafInstanceListRequest {
    /// 待部署的证书 ID。示例值：`heys**heh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_id: Option<String>,
    /// 是否查询缓存，1：是；0：否，默认为查询缓存，缓存半小时。示例值：`1`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_cache: Option<u64>,
    /// 过滤参数列表；FilterKey：domainMatch（查询域名是否匹配的实例列表）FilterValue：1，表示查询匹配；0，表示查询不匹配；默认查询匹配。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub filters: Option<Vec<Filter>>,
    /// 已部署的证书 ID。示例值：`getst**heh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
}

/// `DescribeHostWafInstanceListResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/91650>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostWafInstanceListResponse {
    /// WAF 实例列表，如果没有取到值返回空数组。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<WafInstanceDetail>,
}

/// `UploadCertificateRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41665>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UploadCertificateRequest {
    /// 证书内容。示例值：`-----BEGIN CERTIFICATE----****`
    #[builder(into)]
    pub certificate_public_key: String,
    /// 私钥内容，证书类型为 SVR 时必填，为 CA 时可不填。敏感字段，受 [`SecretString`] 保护。示例值：`-----BEGIN RSA PRIVATE KEY-----`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub certificate_private_key: Option<SecretString>,
    /// 证书类型，默认 SVR。CA = CA 证书，SVR = 服务器证书。示例值：`SVR`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_type: Option<String>,
    /// 备注名称。示例值：`hello`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub alias: Option<String>,
    /// 项目 ID。示例值：`175666`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
    /// 证书用途/证书来源。“CLB，CDN，WAF，LIVE，DDOS”。示例值：`CLB`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub certificate_use: Option<String>,
    /// 标签列表。示例值：`tag:tagvalue`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tags>>,
    /// 相同的证书是否允许重复上传；true：允许上传相同指纹的证书；false：不允许上传相同指纹的证书；默认值：true。示例值：`true`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeatable: Option<bool>,
    /// 私钥密码。敏感字段，受 [`SecretString`] 保护。示例值：`password`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub key_password: Option<SecretString>,
}

/// `UploadCertificateResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/41665>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UploadCertificateResponse {
    /// 证书 ID。示例值：`heyy**hehs`
    pub certificate_id: Option<String>,
    /// 当入参 Repeatable 为 false 的时候返回的重复证书的 ID，注意当用户上传相同的证书超过 5000 张的时候，当前接口会无视入参 Repeatable，直接返回重复证书的 ID。示例值：`heys**jsk`
    pub repeat_cert_id: Option<String>,
}

/// `DescribeHostUploadUpdateRecordDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/120056>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeHostUploadUpdateRecordDetailRequest {
    /// 托管记录 ID。示例值：`1001`
    pub deploy_record_id: u64,
    /// 每页数量，默认为 10，最大为 200，超过 200 则为 200。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 偏移量，默认为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
}

/// `DescribeHostUploadUpdateRecordDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/120056>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeHostUploadUpdateRecordDetailResponse {
    /// 托管记录详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub deploy_record_detail: Vec<DeployRecord>,
}

/// `CheckCertificateExistRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/115917>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CheckCertificateExistRequest {
    /// 证书公钥内容，包含证书链。示例值：`-----BEGIN CERTIFICATE-----`
    #[builder(into)]
    pub certificate_public_key: String,
}

/// `CheckCertificateExistResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/115917>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CheckCertificateExistResponse {
    /// 重复的证书 ID。示例值：`GswyCokt`
    pub repeat_cert_id: Option<String>,
}
