//! 跨接口分组共享的数据类型。
//!
//! 官方文档：<https://cloud.tencent.com/document/product/400/41679>

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

/// 标签。
///
/// 被 `CreateCSR`、`CreateCertificate`、`CreateCertificateByPackage`、`DescribeCSRSet`、`DescribeCertificate`、`DescribeCertificateDetail`、`DescribeCertificates`、`DescribeCompanies`、`DescribeManagerDetail`、`DescribeManagers`、`UpdateCertificateInstance`、`UploadCertificate` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct Tags {
    /// 标签键。示例值：`key`
    #[builder(into)]
    pub tag_key: String,
    /// 标签值。示例值：`value`
    #[builder(into)]
    pub tag_value: String,
}

/// 过滤参数。
///
/// 被证书云资源实例列表接口引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct Filter {
    /// 过滤参数 key。示例值：`DomainMatch`
    #[builder(into)]
    pub filter_key: String,
    /// 过滤参数值。示例值：`1`
    #[builder(into)]
    pub filter_value: String,
}

/// 云资源部署地域。
///
/// 被 `UpdateCertificateInstance`、`UploadUpdateCertificateInstance` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResourceTypeRegions {
    /// 云资源类型，支持 clb、waf、apigateway、cos、tke、tse、tcb。示例值：`clb`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub resource_type: Option<String>,
    /// 地域列表。示例值：`["ap-guangzhou"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub regions: Option<Vec<String>>,
}

/// 证书扩展信息。
///
/// 被 `DescribeCertificate`、`DescribeCertificateDetail`、`DescribeCertificates` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CertificateExtra {
    /// 证书可配置域名数量。示例值：`1`
    pub domain_number: Option<String>,
    /// 续费原证书 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`heysh**h`
    pub origin_certificate_id: Option<String>,
    /// 重颁发证书原始 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`etsvs**he`
    pub replaced_by: Option<String>,
    /// 重颁发证书 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`vsgev**hs`
    pub replaced_for: Option<String>,
    /// 续费证书 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`eyrud**jjs`
    pub renew_order: Option<String>,
    /// 是否是国密证书。示例值：`1`
    #[serde(rename = "SMCert")]
    pub sm_cert: Option<i64>,
    /// 公司类型，取值：1（个人）；2（公司）。示例值：`1`
    pub company_type: Option<i64>,
    /// 下一张订阅服务续期证书 ID。示例值：`te76shrw`
    pub service_renew_certificate_id: Option<String>,
    /// 上一张订阅服务来源证书 ID。示例值：`3jsnskiu`
    pub service_origin_certificate_id: Option<String>,
}

/// 项目信息。
///
/// 被 `DescribeCertificates` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ProjectInfo {
    /// 项目名称。示例值：`zrh-project`
    pub project_name: Option<String>,
    /// 项目创建用户 UIN。示例值：`637273`
    pub project_creator_uin: Option<u64>,
    /// 项目创建时间。示例值：`2018-09-10 20:00:00`
    pub project_create_time: Option<String>,
    /// 项目信息简述。示例值：`hello world`
    pub project_resume: Option<String>,
    /// 用户 UIN。示例值：`167738433`
    pub owner_uin: Option<u64>,
    /// 项目 ID。示例值：`176373`
    pub project_id: Option<String>,
}

/// 证书预审核信息。
///
/// 被 `DescribeCertificates` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PreAuditInfo {
    /// 证书总年限。示例值：`1`
    pub total_period: Option<u64>,
    /// 证书当前年限。示例值：`1`
    pub now_period: Option<u64>,
    /// 证书预审核管理人 ID。示例值：`187377`
    pub manager_id: Option<String>,
}

/// 支持下载的类型。
///
/// 被 `DescribeCertificates` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SupportDownloadType {
    /// 是否可以下载 nginx 可用格式。示例值：`true`
    #[serde(rename = "NGINX")]
    pub nginx: Option<bool>,
    /// 是否可以下载 apache 可用格式。示例值：`true`
    #[serde(rename = "APACHE")]
    pub apache: Option<bool>,
    /// 是否可以下载 tomcat 可用格式。示例值：`true`
    #[serde(rename = "TOMCAT")]
    pub tomcat: Option<bool>,
    /// 是否可以下载 iis 可用格式。示例值：`true`
    #[serde(rename = "IIS")]
    pub iis: Option<bool>,
    /// 是否可以下载 JKS 可用格式。示例值：`true`
    #[serde(rename = "JKS")]
    pub jks: Option<bool>,
    /// 是否可以下载其他格式。示例值：`true`
    #[serde(rename = "OTHER")]
    pub other: Option<bool>,
    /// 是否可以下载根证书。示例值：`true`
    #[serde(rename = "ROOT")]
    pub root: Option<bool>,
}

/// 托管配置信息。
///
/// 被 `DescribeCertificates` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct HostingConfig {
    /// 托管资源替换时间，默认为证书过期前 30 天存在续费证书则替换。示例值：`15`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace_time: Option<u64>,
    /// 托管发送消息类型：0 托管开始前消息提醒；1 托管开始消息提醒；2 托管资源替换失败消息提醒；3 托管资源替换成功消息提醒。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub message_types: Option<Vec<u64>>,
    /// 资源替换开始时间。示例值：`12:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub replace_start_time: Option<String>,
    /// 资源替换结束时间。示例值：`23:00:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub replace_end_time: Option<String>,
}

/// 获取证书列表返回的证书条目。
///
/// 被 `DescribeCertificates` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Certificates {
    /// 用户 UIN。示例值：`815836472`
    pub owner_uin: Option<String>,
    /// 项目 ID。示例值：`27383`
    pub project_id: Option<String>,
    /// 证书来源：trustasia、upload、wosign、sheca。示例值：`upload`
    pub from: Option<String>,
    /// 证书套餐类型。示例值：`2`
    pub package_type: Option<String>,
    /// 证书类型：CA = 客户端证书，SVR = 服务器证书。示例值：`CA`
    pub certificate_type: Option<String>,
    /// 证书产品名称。示例值：`trustasia`
    pub product_zh_name: Option<String>,
    /// 主域名。示例值：`www.***.com`
    pub domain: Option<String>,
    /// 备注名称。示例值：`hello`
    pub alias: Option<String>,
    /// 证书状态。示例值：`0`
    pub status: Option<u64>,
    /// 证书扩展信息。
    pub certificate_extra: Option<CertificateExtra>,
    /// 漏洞扫描状态：INACTIVE = 未开启，ACTIVE = 已开启。示例值：`INACTIVE`
    pub vulnerability_status: Option<String>,
    /// 状态信息。示例值：`wait-issue`
    pub status_msg: Option<String>,
    /// 验证类型。示例值：`DNS_AUTO`
    pub verify_type: Option<String>,
    /// 证书生效时间。时区为 GMT+8:00。示例值：`2018-09-18 20:00:00`
    pub cert_begin_time: Option<String>,
    /// 证书过期时间。时区为 GMT+8:00。示例值：`2019-09-18 20:00:00`
    pub cert_end_time: Option<String>,
    /// 证书有效期，单位（月）。示例值：`1`
    pub validity_period: Option<String>,
    /// 创建时间。时区为 GMT+8:00。示例值：`2018-09-18 20:00:00`
    pub insert_time: Option<String>,
    /// 证书 ID。示例值：`heys**he`
    pub certificate_id: Option<String>,
    /// 证书包含的多个域名（包含主域名）。示例值：`["www.hey**.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_alt_name: Vec<String>,
    /// 证书类型名称。示例值：`TrustAsia TLS RSA CA`
    pub package_type_name: Option<String>,
    /// 状态名称。示例值：`证书已颁发`
    pub status_name: Option<String>,
    /// 是否为 VIP 客户。示例值：`true`
    pub is_vip: Option<bool>,
    /// 是否为 DV 版证书。示例值：`true`
    pub is_dv: Option<bool>,
    /// 是否为泛域名证书。示例值：`true`
    pub is_wildcard: Option<bool>,
    /// 是否启用了漏洞扫描功能。示例值：`true`
    pub is_vulnerability: Option<bool>,
    /// 是否可续费。示例值：`true`
    pub renew_able: Option<bool>,
    /// 项目信息。
    pub project_info: Option<ProjectInfo>,
    /// 关联的云资源，暂不可用。示例值：`["clb"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bound_resource: Vec<String>,
    /// 是否可部署。示例值：`true`
    pub deployable: Option<bool>,
    /// 标签列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tags>,
    /// 是否已忽略到期通知。示例值：`true`
    pub is_ignore: Option<bool>,
    /// 是否国密证书。示例值：`true`
    #[serde(rename = "IsSM")]
    pub is_sm: Option<bool>,
    /// 证书算法。示例值：`RSA`
    pub encrypt_algorithm: Option<String>,
    /// 上传 CA 证书的加密算法。示例值：`["RSA"]`
    #[serde(
        rename = "CAEncryptAlgorithms",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ca_encrypt_algorithms: Vec<String>,
    /// 上传 CA 证书的过期时间。示例值：`["2018-09-18 20:00:00"]`
    #[serde(
        rename = "CAEndTimes",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ca_end_times: Vec<String>,
    /// 上传 CA 证书的通用名称。示例值：`["RootCa"]`
    #[serde(
        rename = "CACommonNames",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ca_common_names: Vec<String>,
    /// 证书预审核信息。
    pub pre_audit_info: Option<PreAuditInfo>,
    /// 是否自动续费。示例值：`1`
    pub auto_renew_flag: Option<u64>,
    /// 托管状态，0 托管中，5 资源替换中，10 托管完成，-1 未托管。示例值：`1`
    pub hosting_status: Option<i64>,
    /// 托管完成时间。示例值：`2018-09-18 20:00:00`
    pub hosting_complete_time: Option<String>,
    /// 托管新证书 ID。示例值：`gegsh**hs`
    pub hosting_renew_cert_id: Option<String>,
    /// 存在的续费证书 ID。示例值：`he**hehs`
    pub has_renew_order: Option<String>,
    /// 重颁发证书原证书是否删除。示例值：`true`
    pub replace_ori_cert_is_delete: Option<bool>,
    /// 是否即将过期，证书即将到期的 30 天内为即将过期。示例值：`true`
    pub is_expiring: Option<bool>,
    /// DV 证书添加验证截止时间，时区为 GMT+8:00。示例值：`2018-09-18 20:00:00`
    #[serde(rename = "DVAuthDeadline")]
    pub dv_auth_deadline: Option<String>,
    /// 域名验证通过时间，时区为 GMT+8:00。示例值：`2018-09-18 20:00:00`
    pub validation_passed_time: Option<String>,
    /// 证书关联的多域名。示例值：`["www.***.com"]`
    #[serde(
        rename = "CertSANs",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub cert_sans: Vec<String>,
    /// 域名验证驳回信息。示例值：`no right`
    pub awaiting_validation_msg: Option<String>,
    /// 是否允许下载。示例值：`true`
    pub allow_download: Option<bool>,
    /// 证书域名是否全部在 DNSPod 托管解析。示例值：`true`
    #[serde(rename = "IsDNSPODResolve")]
    pub is_dnspod_resolve: Option<bool>,
    /// 是否是权益点购买的证书。示例值：`true`
    pub is_package: Option<bool>,
    /// 是否存在私钥密码。示例值：`true`
    pub key_password_custom_flag: Option<bool>,
    /// 支持下载的 WEB 服务器类型。
    pub support_download_type: Option<SupportDownloadType>,
    /// 证书吊销完成时间，时区为 GMT+8:00。示例值：`2018-09-18 20:00:00`
    pub cert_revoked_time: Option<String>,
    /// 托管资源类型列表。示例值：`["clb"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub hosting_resource_types: Vec<String>,
    /// 托管配置信息。注意：此字段可能返回 null，表示取不到有效值。
    pub hosting_config: Option<HostingConfig>,
    /// 是否是上传托管续费证书。示例值：`false`
    pub is_hosting_upload_renew_cert: Option<bool>,
    /// 订阅服务 ID。示例值：`202582827121`
    pub service_id: Option<String>,
    /// 订阅服务状态。示例值：`initing`
    pub service_status: Option<String>,
    /// 订阅服务开始时间。示例值：`2016-06-08 09:42:12`
    pub cert_service_begin_time: Option<String>,
    /// 订阅服务结束时间。示例值：`2016-06-08 09:42:12`
    pub cert_service_end_time: Option<String>,
    /// 是否开启订阅服务共享。示例值：`false`
    pub cert_service_share_enabled: Option<bool>,
    /// 当前订阅服务下已经签发未过期的证书数量。示例值：`4`
    pub cert_service_valid_certificate_count: Option<u64>,
    /// 是否可重新提交。默认值：false。示例值：`false`
    pub resubmit_able: Option<bool>,
}

/// DV 认证信息。
///
/// 被 `DescribeCertificate`、`DescribeCertificateDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DvAuths {
    /// 证书域名验证记录 Key。示例值：`_895b7ee8eb1662e895c90a649c01bc2e.ning****g.online`
    pub dv_auth_key: Option<String>,
    /// 证书域名验证记录值。示例值：`f0923331a7c7598def3fe522dbaab630.7bbc2a79620205e7edf2e3f8028f08dc.cmcdt3ax6qhp87.trust-provider.com`
    pub dv_auth_value: Option<String>,
    /// 证书域名验证域名值。示例值：`ning****ng.online`
    pub dv_auth_domain: Option<String>,
    /// 证书域名验证文件路径，仅 FILE、FILE_PROXY 使用。示例值：`/path`
    pub dv_auth_path: Option<String>,
    /// 证书域名验证子域名。示例值：`_895b7ee8eb1662e895c90a649c01bc2e`
    pub dv_auth_sub_domain: Option<String>,
    /// 证书域名验证类型，取值：TXT、FILE、CNAME。示例值：`TXT`
    pub dv_auth_verify_type: Option<String>,
}

/// 证书域名验证信息。
///
/// 被 `DescribeCertificate`、`DescribeCertificateDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DvAuthDetail {
    /// 证书域名验证记录 Key。注意：此字段可能返回 null，表示取不到有效值。
    pub dv_auth_key: Option<String>,
    /// 证书域名验证记录值。注意：此字段可能返回 null，表示取不到有效值。
    pub dv_auth_value: Option<String>,
    /// 证书域名验证域名值。注意：此字段可能返回 null，表示取不到有效值。
    pub dv_auth_domain: Option<String>,
    /// 证书域名验证文件路径，仅 FILE、FILE_PROXY 使用。注意：此字段可能返回 null，表示取不到有效值。
    pub dv_auth_path: Option<String>,
    /// 证书域名验证子域名。注意：此字段可能返回 null，表示取不到有效值。
    pub dv_auth_key_sub_domain: Option<String>,
    /// 证书域名验证信息，存在多个域名验证使用本字段。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dv_auths: Vec<DvAuths>,
}

/// 付费证书提交的资料信息。
///
/// 被 `DescribeCertificate`、`DescribeCertificateDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubmittedData {
    /// CSR 类型，（online = 在线生成 CSR，parse = 粘贴 CSR）。注意：此字段可能返回 null，表示取不到有效值。示例值：`online`
    pub csr_type: Option<String>,
    /// CSR 内容。注意：此字段可能返回 null，表示取不到有效值。示例值：`content**`
    pub csr_content: Option<String>,
    /// 域名信息。注意：此字段可能返回 null，表示取不到有效值。示例值：`www.q**.com`
    pub certificate_domain: Option<String>,
    /// DNS 信息。注意：此字段可能返回 null，表示取不到有效值。示例值：`["www.***.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain_list: Vec<String>,
    /// 私钥密码。注意：此字段可能返回 null，表示取不到有效值。敏感字段，受 [`SecretString`] 保护。
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub key_password: Option<SecretString>,
    /// 企业或单位名称。注意：此字段可能返回 null，表示取不到有效值。示例值：`Tencent`
    pub organization_name: Option<String>,
    /// 部门。注意：此字段可能返回 null，表示取不到有效值。示例值：`It`
    pub organization_division: Option<String>,
    /// 地址。注意：此字段可能返回 null，表示取不到有效值。示例值：`Shenzhen`
    pub organization_address: Option<String>,
    /// 国家。注意：此字段可能返回 null，表示取不到有效值。示例值：`China`
    pub organization_country: Option<String>,
    /// 市。注意：此字段可能返回 null，表示取不到有效值。示例值：`Shenzhen`
    pub organization_city: Option<String>,
    /// 省。注意：此字段可能返回 null，表示取不到有效值。示例值：`Guangdong`
    pub organization_region: Option<String>,
    /// 邮政编码。注意：此字段可能返回 null，表示取不到有效值。示例值：`137000`
    pub postal_code: Option<String>,
    /// 座机区号。注意：此字段可能返回 null，表示取不到有效值。示例值：`021`
    pub phone_area_code: Option<String>,
    /// 座机号码。注意：此字段可能返回 null，表示取不到有效值。示例值：`021-6367***`
    pub phone_number: Option<String>,
    /// 管理员名。注意：此字段可能返回 null，表示取不到有效值。示例值：`luke`
    pub admin_first_name: Option<String>,
    /// 管理员姓。注意：此字段可能返回 null，表示取不到有效值。示例值：`sky`
    pub admin_last_name: Option<String>,
    /// 管理员电话号码。注意：此字段可能返回 null，表示取不到有效值。示例值：`1886**63636`
    pub admin_phone_num: Option<String>,
    /// 管理员邮箱地址。注意：此字段可能返回 null，表示取不到有效值。示例值：`ttt**@qq.com`
    pub admin_email: Option<String>,
    /// 管理员职位。注意：此字段可能返回 null，表示取不到有效值。示例值：`boss`
    pub admin_position: Option<String>,
    /// 联系人名。注意：此字段可能返回 null，表示取不到有效值。示例值：`luke`
    pub contact_first_name: Option<String>,
    /// 联系人姓。注意：此字段可能返回 null，表示取不到有效值。示例值：`sky`
    pub contact_last_name: Option<String>,
    /// 联系人电话号码。注意：此字段可能返回 null，表示取不到有效值。示例值：`188**777372`
    pub contact_number: Option<String>,
    /// 联系人邮箱地址。注意：此字段可能返回 null，表示取不到有效值。示例值：`ttt**@qq.com`
    pub contact_email: Option<String>,
    /// 联系人职位。注意：此字段可能返回 null，表示取不到有效值。示例值：`Waibao`
    pub contact_position: Option<String>,
    /// 验证类型。注意：此字段可能返回 null，表示取不到有效值。示例值：`DNS`
    pub verify_type: Option<String>,
}

/// 根证书。
///
/// 被 `DescribeCertificateDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RootCertificates {
    /// 国密签名证书。注意：此字段可能返回 null，表示取不到有效值。
    pub sign: Option<String>,
    /// 国密加密证书。注意：此字段可能返回 null，表示取不到有效值。
    pub encrypt: Option<String>,
    /// 标准证书。注意：此字段可能返回 null，表示取不到有效值。
    pub standard: Option<String>,
}

/// 证书基本信息。
///
/// 被 `DescribeCertificateDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CertBasicInfo {
    /// 颁发者。示例值：`USERTrust RSA Certification Authority`
    pub issuer: Option<String>,
    /// 颁发给。示例值：`DNSPod RSA DV`
    pub subject: Option<String>,
    /// 证书指纹。示例值：`881be953a4fd8cab401409b530ee75d1bd171075`
    pub fingerprint: Option<String>,
    /// 证书有效期开始时间。示例值：`2020-09-08 20:00:00`
    pub valid_from: Option<String>,
    /// 证书有效期结束时间。示例值：`2020-12-09 20:00:00`
    pub valid_to: Option<String>,
}

/// 证书操作日志。
///
/// 被 `DescribeCertificateOperateLogs` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OperationLog {
    /// 操作证书动作。示例值：`用户[uin: 100017155920] 申请免费证书 证书[id: LNTHz0N0]`
    pub action: Option<String>,
    /// 操作时间。示例值：`2018-09-10 12:00:00`
    pub created_on: Option<String>,
    /// 主账号。示例值：`18777374`
    pub uin: Option<String>,
    /// 子账号。示例值：`19993484`
    pub sub_account_uin: Option<String>,
    /// 证书 ID。示例值：`heysh*8he`
    pub cert_id: Option<String>,
    /// 操作类型。示例值：`revoke`
    pub r#type: Option<String>,
}

/// 证书域名验证结果。
///
/// 被 `CheckCertificateDomainVerification` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DomainValidationResult {
    /// 证书绑定的域名。示例值：`tencent.com`
    pub domain: Option<String>,
    /// 域名验证类型。示例值：`DNS`
    pub verify_type: Option<String>,
    /// 腾讯云检测结果。示例值：`-1`
    pub local_check: Option<i64>,
    /// CA 检查结果。示例值：`-1`
    pub ca_check: Option<i64>,
    /// 检查失败原因。示例值：`txt record not found`
    pub local_check_fail_reason: Option<String>,
    /// 检查到的值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub check_value: Vec<String>,
    /// 是否被限频拦截。示例值：`false`
    pub frequently: Option<bool>,
    /// 证书是否已经签发。示例值：`false`
    pub issued: Option<bool>,
}

/// 吊销证书域名验证信息。
///
/// 被 `RevokeCertificate` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RevokeDomainValidateAuths {
    /// DV 认证值路径。示例值：`/path`
    pub domain_validate_auth_path: Option<String>,
    /// DV 认证 KEY。示例值：`_revoke_****`
    pub domain_validate_auth_key: Option<String>,
    /// DV 认证值。示例值：`202412241622161uf2e****`
    pub domain_validate_auth_value: Option<String>,
    /// DV 认证域名。示例值：`de.akuri.online`
    pub domain_validate_auth_domain: Option<String>,
}

/// 证书关联资源。
///
/// 被 `DescribeDeployedResources` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployedResources {
    /// 证书 ID。示例值：`nz9ICcbp`
    pub certificate_id: Option<String>,
    /// 数量。示例值：`10`
    pub count: Option<u64>,
    /// 资源标识: clb,cdn,live,waf,antiddos。示例值：`clb`
    pub r#type: Option<String>,
    /// 不建议使用。字段返回和 Resources 相同。本字段后续只返回 null。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resource_ids: Vec<String>,
    /// 关联资源 ID 或关联域名。示例值：`["www.***.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resources: Vec<String>,
}

/// 证书异步任务 ID。
///
/// 被 `CreateCertificateBindResourceSyncTask`、`DeleteCertificates` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CertTaskId {
    /// 证书 ID。示例值：`heys**hh`
    pub cert_id: Option<String>,
    /// 异步任务 ID。示例值：`17653`
    pub task_id: Option<String>,
}

/// 批量删除失败的项。
///
/// 被 `DeleteCertificates` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BatchDeleteFail {
    /// 失败的证书 ID。示例值：`23y5RzQp`
    pub cert_id: Option<String>,
    /// 失败的原因。示例值：`当前证书未过期，不能被删除`
    pub msg: Option<String>,
}

/// 批量删除证书异步任务结果。
///
/// 被 `DescribeDeleteCertificatesTaskResult` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteTaskResult {
    /// 任务 ID。示例值：`188939`
    pub task_id: Option<String>,
    /// 证书 ID。示例值：`hesg**heh`
    pub cert_id: Option<String>,
    /// 异步查询结果：0 任务进行中、1 任务成功、2 任务失败、3 未授权服务角色、4 有未解绑的云资源、5 查询关联云资源超时。示例值：`0`
    pub status: Option<u64>,
    /// 错误信息。示例值：`no region`
    pub error: Option<String>,
    /// 当前结果缓存时间。示例值：`2018-09-10 12:00:00`
    pub cache_time: Option<String>,
    /// 包含的域名。示例值：`["www.**.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domains: Vec<String>,
}

/// 关联云资源错误信息。
///
/// 被 `DescribeCertificateBindResourceTaskResult` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Error {
    /// 异常错误码。示例值：`FailedOperation.AutoRenewCertificateTypeInvalid`
    pub code: Option<String>,
    /// 异常错误信息。示例值：`证书类型不支持自动续费`
    pub message: Option<String>,
}

/// 绑定资源地域结果。
///
/// 被 `DescribeCertificateBindResourceTaskResult` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BindResourceRegionResult {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 关联资源总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 是否查询异常。示例值：`no result`
    pub error: Option<String>,
}

/// 绑定资源结果。
///
/// 被 `DescribeCertificateBindResourceTaskResult` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BindResourceResult {
    /// 资源类型：clb、cdn、waf、live、vod、ddos、tke、apigateway、tcb、teo。示例值：`clb`
    pub resource_type: Option<String>,
    /// 绑定资源地域结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bind_resource_region_result: Vec<BindResourceRegionResult>,
}

/// 异步任务证书关联云资源结果。
///
/// 被 `DescribeCertificateBindResourceTaskResult` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SyncTaskBindResourceResult {
    /// 任务 ID。示例值：`1763773`
    pub task_id: Option<String>,
    /// 关联云资源结果。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bind_resource_result: Vec<BindResourceResult>,
    /// 关联云资源异步查询结果：0 查询中，1 查询成功，2 查询异常。示例值：`0`
    pub status: Option<u64>,
    /// 关联云资源错误信息。注意：此字段可能返回 null，表示取不到有效值。
    pub error: Option<Error>,
    /// 当前结果缓存时间。示例值：`2018-09-10 12:00:00`
    pub cache_time: Option<String>,
}

/// 更新异步任务进度地域结果。
///
/// 被 `UpdateCertificateInstance`、`UploadUpdateCertificateInstance` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateSyncProgressRegion {
    /// 地域。注意：此字段可能返回 null，表示取不到有效值。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 总数。注意：此字段可能返回 null，表示取不到有效值。示例值：`2`
    pub total_count: Option<u64>,
    /// 执行完成数量。注意：此字段可能返回 null，表示取不到有效值。示例值：`2`
    pub offset_count: Option<u64>,
    /// 异步更新进度状态：0 待处理，1 已处理，3 处理中。注意：此字段可能返回 null，表示取不到有效值。示例值：`1`
    pub status: Option<u64>,
}

/// 更新异步任务进度。
///
/// 被 `UpdateCertificateInstance`、`UploadUpdateCertificateInstance` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateSyncProgress {
    /// 资源类型。注意：此字段可能返回 null，表示取不到有效值。示例值：`CLB`
    pub resource_type: Option<String>,
    /// 地域结果列表。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub update_sync_progress_regions: Vec<UpdateSyncProgressRegion>,
    /// 异步更新进度状态：0 待处理，1 已处理，3 处理中。注意：此字段可能返回 null，表示取不到有效值。示例值：`0`
    pub status: Option<u64>,
}

/// 公司信息。
///
/// 被 `DescribeCompanies`、`DescribeManagerDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CompanyInfo {
    /// 公司名称。示例值：`Tencent`
    pub company_name: Option<String>,
    /// 公司 ID。示例值：`178283`
    pub company_id: Option<u64>,
    /// 公司所在国家。示例值：`China`
    pub company_country: Option<String>,
    /// 公司所在省份。示例值：`Guangdong`
    pub company_province: Option<String>,
    /// 公司所在城市。示例值：`Shenzhen`
    pub company_city: Option<String>,
    /// 公司所在详细地址。示例值：`Binhai****`
    pub company_address: Option<String>,
    /// 公司电话。示例值：`27384893`
    pub company_phone: Option<String>,
    /// 公司证件类型，取值范围：TYDMZ（统一社会信用代码）：仅 CFCA 类型证书需要使用本字段，其他类型证书不需要使用本字段；OTHERS（其他）。示例值：`TYDMZ`
    pub id_type: Option<String>,
    /// 公司证件号码。示例值：`11532xxxxxxxx24820`
    pub id_number: Option<String>,
    /// 标签。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tags>,
}

/// 管理人预审核域名。
///
/// 被 `DescribeManagerDetail`、`DescribeManagers` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagerPreAuditDomain {
    /// 预审核域名信息。示例值：`tencent.com`
    pub domain: Option<String>,
    /// 预审核域名创建时间。示例值：`2025-01-01 08:00:00`
    pub create_time: Option<String>,
    /// 预审核域名过期时间。示例值：`2026-01-01 08:00:00`
    pub expire_time: Option<String>,
}

/// 管理人审核状态信息。
///
/// 被 `DescribeManagerDetail`、`DescribeManagers` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagerStatusInfo {
    /// 审核类型，枚举值：ov、ev。示例值：`ov`
    pub r#type: Option<String>,
    /// 审核状态，枚举值：pending、completed、invalid、submitted、expiring、expired。示例值：`pending`
    pub status: Option<String>,
    /// 创建时间。示例值：`2018-09-10 20:00:00`
    pub create_time: Option<String>,
    /// 过期时间。示例值：`2019-09-10 20:00:00`
    pub expire_time: Option<String>,
    /// 管理人预审核的域名列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub manager_pre_audit_domains: Vec<ManagerPreAuditDomain>,
}

/// 管理人信息。
///
/// 被 `DescribeManagers` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ManagerInfo {
    /// 状态: audit: 审核中 ok: 审核通过 invalid: 失效 expiring: 即将过期 expired: 已过期。示例值：`audit`
    pub status: Option<String>,
    /// 管理人姓名。示例值：`luke`
    pub manager_first_name: Option<String>,
    /// 管理人姓名。示例值：`sky`
    pub manager_last_name: Option<String>,
    /// 管理人职位。示例值：`Waibao`
    pub manager_position: Option<String>,
    /// 管理人电话。示例值：`188**77373`
    pub manager_phone: Option<String>,
    /// 管理人邮箱。示例值：`173**@qq.com`
    pub manager_mail: Option<String>,
    /// 管理人所属部门。示例值：`IT`
    pub manager_department: Option<String>,
    /// 创建时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2018-09-10 00:00:00`
    pub create_time: Option<String>,
    /// 管理人域名数量。示例值：`10`
    pub domain_count: Option<u64>,
    /// 管理人证书数量。示例值：`1`
    pub cert_count: Option<u64>,
    /// 管理人 ID。示例值：`17777`
    pub manager_id: Option<u64>,
    /// 审核有效到期时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2019-09-10 00:00:00`
    pub expire_time: Option<String>,
    /// 最近一次提交审核时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2018-09-10 00:00:00`
    pub submit_audit_time: Option<String>,
    /// 审核通过时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2018-09-10 00:00:00`
    pub verify_time: Option<String>,
    /// 具体审核状态信息。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub status_info: Vec<ManagerStatusInfo>,
    /// 标签。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tags>,
}

/// 权益包转出信息。
///
/// 被 `DescribePackages` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PackageTransferOutInfo {
    /// 权益包 ID。示例值：`pid-****`
    pub package_id: Option<String>,
    /// 转移码。示例值：`trans-****`
    pub transfer_code: Option<String>,
    /// 本次转移点数。示例值：`1`
    pub transfer_count: Option<u64>,
    /// 转入的 PackageID。示例值：`pid-****`
    pub receive_package_id: Option<String>,
    /// 本次转移过期时间。示例值：`2018-09-10 12:00:00`
    pub expire_time: Option<String>,
    /// 本次转移生成时间。示例值：`2018-09-10 12:00:00`
    pub create_time: Option<String>,
    /// 本次转移更新时间。示例值：`2018-09-10 12:00:00`
    pub update_time: Option<String>,
    /// 转移状态。示例值：`done`
    pub transfer_status: Option<String>,
    /// 接收者 UIN。示例值：`18747373`
    pub receiver_uin: Option<u64>,
    /// 接收时间。示例值：`2018-09-10 12:00:00`
    pub receive_time: Option<String>,
}

/// 权益包信息。
///
/// 被 `DescribePackages` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PackageInfo {
    /// 权益包 ID。示例值：`pid-*`
    pub package_id: Option<String>,
    /// 权益包内权益点总量。示例值：`10`
    pub total: Option<u64>,
    /// 权益包内权益点余量。示例值：`10`
    pub balance: Option<u64>,
    /// 权益包名称。示例值：`zrh权益包`
    pub r#type: Option<String>,
    /// 权益点是转入时，来源信息。注意：此字段可能返回 null，表示取不到有效值。示例值：`1784894993`
    pub source_uin: Option<u64>,
    /// 权益点状态。示例值：`used`
    pub status: Option<String>,
    /// 过期时间。示例值：`2018-09-10 12:00:00`
    pub expire_time: Option<String>,
    /// 更新时间。示例值：`2018-09-10 12:00:00`
    pub update_time: Option<String>,
    /// 生成时间。示例值：`2018-09-10 12:00:00`
    pub create_time: Option<String>,
    /// 来源类型。示例值：`source`
    pub source_type: Option<String>,
    /// 转移信息。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub transfer_out_infos: Vec<PackageTransferOutInfo>,
}

/// CSR 列表条目。
///
/// 被 `DescribeCSRSet` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CSRItem {
    /// CSR Id 标识。示例值：`178833`
    pub id: Option<u64>,
    /// 账号。示例值：`18384783`
    pub owner_uin: Option<String>,
    /// 域名。示例值：`www.****.com`
    pub domain: Option<String>,
    /// 企业/单位名称。示例值：`Tencent`
    pub organization: Option<String>,
    /// 部门。示例值：`It`
    pub department: Option<String>,
    /// 邮箱。示例值：`hj***@qq.com`
    pub email: Option<String>,
    /// 省份。示例值：`Guangdong`
    pub province: Option<String>,
    /// 城市。示例值：`Shenzhen`
    pub city: Option<String>,
    /// 国家。示例值：`China`
    pub country: Option<String>,
    /// 备注。示例值：`hello`
    pub remarks: Option<String>,
    /// 状态。示例值：`1`
    pub status: Option<u64>,
    /// 创建时间。示例值：`2018-09-10 12:00:00`
    pub create_time: Option<String>,
    /// 算法。示例值：`RSA`
    pub encrypt_algo: Option<String>,
    /// 算法参数。示例值：`2048`
    pub key_parameter: Option<String>,
    /// 标签。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tags: Vec<Tags>,
    /// SAN 域名。示例值：`["a.zrhh.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_alt_name: Vec<String>,
}

/// CLB 监听器绑定的证书数据。
///
/// 被 `DescribeHostClbInstanceList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Certificate {
    /// 证书 ID。示例值：`heysh**he`
    pub cert_id: Option<String>,
    /// 证书绑定的域名。示例值：`www.***.com`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub dns_names: Vec<String>,
    /// 根证书 ID。示例值：`hesy**nnn`
    pub cert_ca_id: Option<String>,
    /// 证书认证模式：UNIDIRECTIONAL 单向认证，MUTUAL 双向认证。示例值：`UNIDIRECTIONAL`
    #[serde(rename = "SSLMode")]
    pub ssl_mode: Option<String>,
}

/// CLB 监听器规则。
///
/// 被 `DescribeHostClbInstanceList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClbListenerRule {
    /// 规则 ID。示例值：`loc-fcyk****`
    pub location_id: Option<String>,
    /// 规则绑定的域名。示例值：`www.****.com`
    pub domain: Option<String>,
    /// 规则是否匹配待绑定证书的域名。示例值：`true`
    pub is_match: Option<bool>,
    /// 规则已绑定的证书数据。
    pub certificate: Option<Certificate>,
    /// 不匹配域名列表。示例值：`["www.***.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub no_match_domains: Vec<String>,
    /// 规则绑定的路径。示例值：`/url`
    pub url: Option<String>,
}

/// CLB 监听器。
///
/// 被 `DescribeHostClbInstanceList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClbListener {
    /// 监听器 ID。示例值：`lbl-*`
    pub listener_id: Option<String>,
    /// 监听器名称。示例值：`zrh`
    pub listener_name: Option<String>,
    /// 是否开启 SNI，1 为开启，0 为关闭。示例值：`1`
    pub sni_switch: Option<u64>,
    /// 监听器协议类型，HTTPS|TCP_SSL。示例值：`HTTPS`
    pub protocol: Option<String>,
    /// 监听器绑定的证书数据。
    pub certificate: Option<Certificate>,
    /// 监听器规则列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub rules: Vec<ClbListenerRule>,
    /// 不匹配域名列表。示例值：`["www.****.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub no_match_domains: Vec<String>,
}

/// CLB 实例详情。
///
/// 被 `DescribeHostClbInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClbInstanceDetail {
    /// CLB 实例 ID。示例值：`lb-*`
    pub load_balancer_id: Option<String>,
    /// CLB 实例名称。示例值：`zrhclb`
    pub load_balancer_name: Option<String>,
    /// CLB 监听器列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub listeners: Vec<ClbListener>,
    /// 负载均衡类型，0 传统型负载均衡；1 应用型负载均衡。示例值：`0`
    pub forward: Option<u64>,
}

/// 按地域分组的 CLB 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ClbInstanceList {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// CLB 实例详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<ClbInstanceDetail>,
    /// 该地域下 Clb 实例总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 是否查询异常。示例值：`no region`
    pub error: Option<String>,
}

/// COS 实例详情。
///
/// 被 `DescribeHostCosInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CosInstanceDetail {
    /// 域名。示例值：`www.***.com`
    pub domain: Option<String>,
    /// 已绑定的证书 ID。示例值：`heysy**hshw`
    pub cert_id: Option<String>,
    /// ENABLED: 域名上线状态 DISABLED: 域名下线状态。示例值：`ENABLED`
    pub status: Option<String>,
    /// 存储桶名称。示例值：`cos-*`
    pub bucket: Option<String>,
    /// 存储桶地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
}

/// 按地域分组的 COS 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct COSInstanceList {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 实例详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<CosInstanceDetail>,
    /// 地域下总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 错误信息。示例值：`no region`
    pub error: Option<String>,
}

/// CDN 实例详情。
///
/// 被 `DescribeHostCdnInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CdnInstanceDetail {
    /// 域名。示例值：`www.***.com`
    pub domain: Option<String>,
    /// 已部署证书 ID。示例值：`heys**ejj`
    pub cert_id: Option<String>,
    /// 域名状态 rejected：域名审核未通过，域名备案过期/被注销导致，processing：部署中，online：已启动，offline：已关闭。示例值：`online`
    pub status: Option<String>,
    /// 域名计费状态，on 表示开启，off 表示关闭。示例值：`on`
    pub https_billing_switch: Option<String>,
}

/// 按地域分组的 CDN 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CdnInstanceList {
    /// 该地域下 CDN 域名总数。示例值：`10`
    pub total_count: Option<u64>,
    /// CDN 域名详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<CdnInstanceDetail>,
    /// 是否查询异常。示例值：`no result`
    pub error: Option<String>,
}

/// DDoS 实例详情。
///
/// 被 `DescribeHostDdosInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DdosInstanceDetail {
    /// 域名。示例值：`www.hr**.com`
    pub domain: Option<String>,
    /// 实例 ID。示例值：`ddos-****`
    pub instance_id: Option<String>,
    /// 协议类型。示例值：`https`
    pub protocol: Option<String>,
    /// 证书 ID。示例值：`www.***.com`
    pub cert_id: Option<String>,
    /// 转发端口。示例值：`80`
    pub virtual_port: Option<String>,
}

/// 按地域分组的 DDoS 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DdosInstanceList {
    /// 该地域下 ddos 域名总数。示例值：`10`
    pub total_count: Option<u64>,
    /// ddos 实例详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<DdosInstanceDetail>,
    /// 是否查询异常。示例值：`no region`
    pub error: Option<String>,
}

/// Lighthouse 实例详情。
///
/// 被 `DescribeHostLighthouseInstanceList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LighthouseInstanceDetail {
    /// 实例 ID。示例值：`lh-*`
    pub instance_id: Option<String>,
    /// 实例名称。示例值：`zrh-self`
    pub instance_name: Option<String>,
    /// IP 地址。示例值：`["192.0.9.1"]`
    #[serde(
        rename = "IP",
        default,
        deserialize_with = "tencent_cloud_common::null_to_default"
    )]
    pub ip: Vec<String>,
    /// 可选择域名。示例值：`["www.h**.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domain: Vec<String>,
}

/// 直播实例详情。
///
/// 被 `DescribeHostLiveInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LiveInstanceDetail {
    /// 域名。示例值：`ww.***.com`
    pub domain: Option<String>,
    /// 已绑定的证书 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`heysh**h`
    pub cert_id: Option<String>,
    /// -1：域名未关联证书。1：域名 https 已开启。0：域名 https 已关闭。示例值：`-1`
    pub status: Option<i64>,
}

/// 按地域分组的直播实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct LiveInstanceList {
    /// 该地域下 live 实例总数。示例值：`10`
    pub total_count: Option<u64>,
    /// live 实例详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<LiveInstanceDetail>,
    /// 是否查询异常。注意：此字段可能返回 null，表示取不到有效值。示例值：`no region`
    pub error: Option<String>,
}

/// API 网关实例详情。
///
/// 被 `DescribeHostApiGatewayInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApiGatewayInstanceDetail {
    /// 实例 ID。示例值：`svc-**`
    pub service_id: Option<String>,
    /// 实例名称。示例值：`hannafeta`
    pub service_name: Option<String>,
    /// 域名。示例值：`www`
    pub domain: Option<String>,
    /// 证书 ID。示例值：`hehs**hes`
    pub cert_id: Option<String>,
    /// 使用协议。示例值：`https`
    pub protocol: Option<String>,
}

/// 按地域分组的 API 网关实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ApiGatewayInstanceList {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// apigateway 实例详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<ApiGatewayInstanceDetail>,
    /// 该地域下 apigateway 实例总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 是否查询异常。示例值：`no service`
    pub error: Option<String>,
}

/// TEO 实例详情。
///
/// 被 `DescribeHostTeoInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TeoInstanceDetail {
    /// 域名。示例值：`www.***.com`
    pub host: Option<String>,
    /// 证书 ID。示例值：`ejs**eb`
    pub cert_id: Option<String>,
    /// 区域 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`zone-**`
    pub zone_id: Option<String>,
    /// 域名状态 deployed：已部署；processing：部署中；applying：申请中；failed：申请失败；issued：绑定失败。示例值：`deployed`
    pub status: Option<String>,
    /// 证书加密算法。示例值：`RSA`
    pub algorithm: Option<String>,
}

/// TEO 实例列表。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TeoInstanceList {
    /// edgeone 实例详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<TeoInstanceDetail>,
    /// edgeone 实例总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 是否查询异常。注意：此字段可能返回 null，表示取不到有效值。示例值：`no region`
    pub error: Option<String>,
}

/// TKE Ingress 详情。
///
/// 被 `DescribeHostTkeInstanceList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TkeIngressDetail {
    /// ingress 名称。示例值：`ingress-***`
    pub ingress_name: Option<String>,
    /// tls 域名列表。示例值：`["hhh**.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub tls_domains: Vec<String>,
    /// ingress 域名列表。示例值：`["hhh**.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domains: Vec<String>,
}

/// TKE Secret 详情。
///
/// 被 `DescribeHostTkeInstanceList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TkeSecretDetail {
    /// secret 名称。示例值：`secret-***`
    pub name: Option<String>,
    /// 证书 ID。示例值：`heys**he`
    pub cert_id: Option<String>,
    /// ingress 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ingress_list: Vec<TkeIngressDetail>,
    /// 和新证书不匹配的域名列表。注意：此字段可能返回 null，表示取不到有效值。示例值：`["www.h**m.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub no_match_domains: Vec<String>,
}

/// TKE 命名空间详情。
///
/// 被 `DescribeHostTkeInstanceList` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TkeNameSpaceDetail {
    /// namespace 名称。示例值：`tke-zrh`
    pub name: Option<String>,
    /// secret 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub secret_list: Vec<TkeSecretDetail>,
}

/// TKE 实例详情。
///
/// 被 `DescribeHostTkeInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TkeInstanceDetail {
    /// 集群 ID。示例值：`cls-lqet***`
    pub cluster_id: Option<String>,
    /// 集群名称。示例值：`zrh`
    pub cluster_name: Option<String>,
    /// 集群命名空间列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub namespace_list: Vec<TkeNameSpaceDetail>,
    /// 集群类型。示例值：`MANAGED_CLUSTER`
    pub cluster_type: Option<String>,
    /// 集群版本。示例值：`1.26.1`
    pub cluster_version: Option<String>,
}

/// 按地域分组的 TKE 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TkeInstanceList {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// tke 实例详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<TkeInstanceDetail>,
    /// 该地域下 tke 实例总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 是否查询异常。注意：此字段可能返回 null，表示取不到有效值。示例值：`no region`
    pub error: Option<String>,
}

/// VOD 实例详情。
///
/// 被 `DescribeHostVodInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VodInstanceDetail {
    /// 域名。示例值：`qq.com`
    pub domain: Option<String>,
    /// 证书 ID。示例值：`asdasd`
    pub cert_id: Option<String>,
}

/// VOD 实例列表。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VODInstanceList {
    /// vod 实例详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<VodInstanceDetail>,
    /// 该地域下 vod 实例总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 是否查询异常。注意：此字段可能返回 null，表示取不到有效值。示例值：`no region`
    pub error: Option<String>,
}

/// WAF 实例详情。
///
/// 被 `DescribeHostWafInstanceList`、`DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WafInstanceDetail {
    /// 域名。示例值：`www.hy**.com`
    pub domain: Option<String>,
    /// 证书 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`hey*hhs`
    pub cert_id: Option<String>,
    /// 是否保持长连接，1 是，0 否。注意：此字段可能返回 null，表示取不到有效值。示例值：`1`
    pub keepalive: Option<u64>,
}

/// 按地域分组的 WAF 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WafInstanceList {
    /// 地域。示例值：`ap-guanzhou`
    pub region: Option<String>,
    /// waf 实例详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<WafInstanceDetail>,
    /// 该地域下 waf 实例总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 是否查询异常。注意：此字段可能返回 null，表示取不到有效值。示例值：`no region`
    pub error: Option<String>,
}

/// 网关证书。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GatewayCertificate {
    /// 网关证书 ID。示例值：`api-gate-***`
    pub id: Option<String>,
    /// 网关证书名称。示例值：`zrh`
    pub name: Option<String>,
    /// 绑定域名。示例值：`www.***.com`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub bind_domains: Vec<String>,
    /// 证书来源。示例值：`upload`
    pub cert_source: Option<String>,
    /// 当前绑定的 SSL 证书 ID。示例值：`heysh**he`
    pub cert_id: Option<String>,
}

/// TSE 实例详情。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TSEInstanceDetail {
    /// 网关 ID。示例值：`gateway-2ae9****`
    pub gateway_id: Option<String>,
    /// 网关名称。示例值：`zrh-gateway`
    pub gateway_name: Option<String>,
    /// 网关证书列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub certificate_list: Vec<GatewayCertificate>,
}

/// 按地域分组的 TSE 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TSEInstanceList {
    /// TSE 实例详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<TSEInstanceDetail>,
    /// 该地域下 TSE 实例总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 是否查询异常。注意：此字段可能返回 null，表示取不到有效值。示例值：`no region`
    pub error: Option<String>,
}

/// TCB 环境。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCBEnvironment {
    /// 唯一 ID。示例值：`tcb-****`
    #[serde(rename = "ID")]
    pub id: Option<String>,
    /// 来源。示例值：`original`
    pub source: Option<String>,
    /// 名称。示例值：`zrh`
    pub name: Option<String>,
    /// 状态。示例值：`normal`
    pub status: Option<String>,
}

/// TCB 访问服务实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCBAccessInstance {
    /// 域名。示例值：`www.he**.com`
    pub domain: Option<String>,
    /// 状态。示例值：`1`
    pub status: Option<u64>,
    /// 统一域名状态。示例值：`1`
    pub union_status: Option<u64>,
    /// 是否被抢占。被抢占表示域名被其他环境绑定了，需要解绑或者重新绑定。示例值：`1`
    pub is_preempted: Option<bool>,
    /// ICP 黑名单封禁状态，0-未封禁，1-封禁。示例值：`1`
    #[serde(rename = "ICPStatus")]
    pub icp_status: Option<u64>,
    /// 已绑定证书 ID。示例值：`heyhs*8he`
    pub old_certificate_id: Option<String>,
}

/// TCB 访问服务。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCBAccessService {
    /// 实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<TCBAccessInstance>,
    /// 数量。示例值：`10`
    pub total_count: Option<u64>,
}

/// TCB 静态托管实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCBHostInstance {
    /// 域名。示例值：`www.**.com`
    pub domain: Option<String>,
    /// 状态。示例值：`normal`
    pub status: Option<String>,
    /// 解析状态。示例值：`normal`
    #[serde(rename = "DNSStatus")]
    pub dns_status: Option<String>,
    /// 已绑定证书 ID。示例值：`heys*8he`
    pub old_certificate_id: Option<String>,
}

/// TCB 静态托管服务。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCBHostService {
    /// 实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<TCBHostInstance>,
    /// 数量。示例值：`10`
    pub total_count: Option<u64>,
}

/// TCB 环境实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCBEnvironments {
    /// tcb 环境。注意：此字段可能返回 null，表示取不到有效值。
    pub environment: Option<TCBEnvironment>,
    /// 访问服务。注意：此字段可能返回 null，表示取不到有效值。
    pub access_service: Option<TCBAccessService>,
    /// 静态托管。注意：此字段可能返回 null，表示取不到有效值。
    pub host_service: Option<TCBHostService>,
}

/// 按地域分组的 TCB 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TCBInstanceList {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// tcb 环境实例详情。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub environments: Vec<TCBEnvironments>,
    /// 是否查询异常。注意：此字段可能返回 null，表示取不到有效值。示例值：`no region`
    pub error: Option<String>,
}

/// TDMQ 实例详情。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TDMQInstanceDetail {
    /// 实例 ID。示例值：`amqp-mmgev82b`
    pub instance_id: Option<String>,
    /// 实例名称。示例值：`腾讯云证书实例`
    pub instance_name: Option<String>,
    /// 实例状态。示例值：`1`
    pub instance_status: Option<String>,
    /// 服务端证书 ID。示例值：`23tco1AK`
    pub cert_id: Option<String>,
    /// CA 证书 ID。示例值：`OMt8o1KK`
    pub ca_cert_id: Option<String>,
    /// 不匹配的域名列表。示例值：`["www.qq.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub no_match_domains: Vec<String>,
}

/// 按地域分组的 TDMQ 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct TDMQInstanceList {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 实例详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<TDMQInstanceDetail>,
    /// 地域下总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 错误信息。示例值：`no region`
    pub error: Option<String>,
}

/// MQTT 实例详情。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MQTTInstanceDetail {
    /// 实例 ID。示例值：`zrh-xxxx`
    pub instance_id: Option<String>,
    /// 实例名称。示例值：`腾讯云Mqtt实例`
    pub instance_name: Option<String>,
    /// 实例状态。示例值：`RUNNING`
    pub instance_status: Option<String>,
    /// 不匹配的域名列表。示例值：`["www.qq.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub no_match_domains: Vec<String>,
    /// 服务端证书列表。示例值：`["hdejkkk","eydhens"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub server_cert_id_list: Vec<String>,
    /// CA 证书列表。示例值：`["hdejkkk","eydhens"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ca_cert_id_list: Vec<String>,
}

/// 按地域分组的 MQTT 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct MQTTInstanceList {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 实例详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<MQTTInstanceDetail>,
    /// 地域下总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 错误信息。示例值：`no region`
    pub error: Option<String>,
}

/// GAAP 监听器详情。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GAAPListenerDetail {
    /// 监听器状态。示例值：`ACTIVE`
    pub listener_status: Option<String>,
    /// 监听器 ID。示例值：`lsr-xxxx`
    pub listener_id: Option<String>,
    /// 监听器名称。示例值：`GAAP监听器`
    pub listener_name: Option<String>,
    /// 不匹配的域名列表。示例值：`["www.qq.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub no_match_domains: Vec<String>,
    /// 实例绑定的证书列表。示例值：`["hehegts"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cert_id_list: Vec<String>,
    /// 监听器协议。示例值：`HTTPS`
    pub protocol: Option<String>,
}

/// GAAP 实例详情。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GAAPInstanceDetail {
    /// 实例 ID。示例值：`zrh-xxxx`
    pub instance_id: Option<String>,
    /// 监听器列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub listener_list: Vec<GAAPListenerDetail>,
    /// 加速实例名称。示例值：`加速实例`
    pub instance_name: Option<String>,
}

/// GAAP 实例列表。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GAAPInstanceList {
    /// 实例详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<GAAPInstanceDetail>,
    /// 总数。示例值：`10`
    pub total_count: Option<u64>,
    /// 错误信息。示例值：`wrong`
    pub error: Option<String>,
}

/// SCF 实例详情。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SCFInstanceDetail {
    /// 证书 ID。示例值：`Psjujsuh`
    pub certificate_id: Option<String>,
    /// 协议。示例值：`HTTP&HTTPS`
    pub protocol: Option<String>,
    /// 域名。示例值：`www.ksk.com`
    pub domain: Option<String>,
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
}

/// 按地域分组的 SCF 实例。
///
/// 被 `DescribeCertificateBindResourceTaskDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SCFInstanceList {
    /// 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// SCF 实例详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub instance_list: Vec<SCFInstanceDetail>,
    /// 错误信息。示例值：`fail`
    pub error: Option<String>,
    /// 地域下总数。示例值：`1`
    pub total_count: Option<u64>,
}

/// 部署记录详情。
///
/// 被 `DescribeHostDeployRecordDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployRecordDetail {
    /// 部署记录详情 ID。示例值：`17990`
    pub id: Option<u64>,
    /// 部署证书 ID。示例值：`heysh**nens`
    pub cert_id: Option<String>,
    /// 原绑定证书 ID。示例值：`ehy**nsn`
    pub old_cert_id: Option<String>,
    /// 部署实例 ID。示例值：`lb-****`
    pub instance_id: Option<String>,
    /// 部署实例名称。示例值：`zrh`
    pub instance_name: Option<String>,
    /// 部署监听器 ID。示例值：`lbl-****`
    pub listener_id: Option<String>,
    /// 部署域名列表。示例值：`["www.**.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domains: Vec<String>,
    /// 部署监听器协议。示例值：`https`
    pub protocol: Option<String>,
    /// 部署状态。示例值：`1`
    pub status: Option<u64>,
    /// 部署错误信息。示例值：`no domain`
    pub error_msg: Option<String>,
    /// 部署记录详情创建时间。示例值：`2028-09-08 23:00:00`
    pub create_time: Option<String>,
    /// 部署记录详情最后一次更新时间。示例值：`2028-09-08 24:00:00`
    pub update_time: Option<String>,
    /// 部署监听器名称。示例值：`zrh`
    pub listener_name: Option<String>,
    /// 是否开启 SNI。示例值：`0`
    pub sni_switch: Option<u64>,
    /// COS 存储桶名称。示例值：`cos-****`
    pub bucket: Option<String>,
    /// 命名空间名称。示例值：`zrhname`
    pub namespace: Option<String>,
    /// secret 名称。示例值：`testSc`
    pub secret_name: Option<String>,
    /// 端口。示例值：`90`
    pub port: Option<u64>,
    /// TCB 环境 ID。示例值：`tcb-****`
    pub env_id: Option<String>,
    /// 部署的 TCB 类型。示例值：`tcb`
    #[serde(rename = "TCBType")]
    pub tcb_type: Option<String>,
    /// 部署的 TCB 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 部署 CLB 监听器的 Url。示例值：`["/zrh1","/zrh2"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub url: Vec<String>,
    /// 当前部署证书加密算法。示例值：`RSA`
    pub algorithm: Option<String>,
    /// 原证书加密算法。示例值：`RSA`
    pub old_algorithm: Option<String>,
    /// 实例状态，不同云产品状态不一样。示例值：`HEALTHY`
    pub instance_status: Option<String>,
    /// 监听器状态。示例值：`ACTIVE`
    pub listener_status: Option<String>,
}

/// 证书部署记录。
///
/// 被 `DescribeHostDeployRecord` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployRecordInfo {
    /// 部署记录 ID。示例值：`1783883`
    pub id: Option<u64>,
    /// 部署证书 ID。示例值：`jejeus**he`
    pub cert_id: Option<String>,
    /// 部署资源类型。示例值：`CLB`
    pub resource_type: Option<String>,
    /// 部署地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 部署状态: 0 未开始，1 成功，2 失败。示例值：`1`
    pub status: Option<u64>,
    /// 部署时间。示例值：`2018-09-18 20:00:00`
    pub create_time: Option<String>,
    /// 最近一次更新时间。示例值：`2018-09-19 20:00:00`
    pub update_time: Option<String>,
}

/// 上传更新托管记录详情。
///
/// 被 `DescribeHostUploadUpdateRecordDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployRecordItem {
    /// 部署记录详情 ID。示例值：`17990`
    pub id: Option<u64>,
    /// 原绑定证书 ID。示例值：`ehy**nsn`
    pub old_cert_id: Option<String>,
    /// 部署实例 ID。示例值：`lb-****`
    pub instance_id: Option<String>,
    /// 部署实例名称。示例值：`zrh`
    pub instance_name: Option<String>,
    /// 部署监听器 ID。示例值：`lbl-****`
    pub listener_id: Option<String>,
    /// 部署域名列表。示例值：`["www.**.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domains: Vec<String>,
    /// 部署监听器协议。示例值：`https`
    pub protocol: Option<String>,
    /// 部署状态。示例值：`1`
    pub status: Option<u64>,
    /// 部署错误信息。示例值：`no domain`
    pub error_msg: Option<String>,
    /// 部署记录详情创建时间。示例值：`2028-09-08 23:00:00`
    pub create_time: Option<String>,
    /// 部署记录详情最后一次更新时间。示例值：`2028-09-08 24:00:00`
    pub update_time: Option<String>,
    /// 部署监听器名称。示例值：`zrh`
    pub listener_name: Option<String>,
    /// 是否开启 SNI。示例值：`0`
    pub sni_switch: Option<u64>,
    /// COS 存储桶名称。示例值：`cos-****`
    pub bucket: Option<String>,
    /// 命名空间名称。示例值：`zrhname`
    pub namespace: Option<String>,
    /// secret 名称。示例值：`testSc`
    pub secret_name: Option<String>,
    /// 端口。示例值：`90`
    pub port: Option<u64>,
    /// 部署的 TCB 地域。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 负载均衡类型，0 传统型负载均衡；1 应用型负载均衡。示例值：`0`
    pub forward: Option<u64>,
    /// 证书认证模式：UNIDIRECTIONAL 单向认证，MUTUAL 双向认证。示例值：`UNIDIRECTIONAL`
    #[serde(rename = "SSLMode")]
    pub ssl_mode: Option<String>,
    /// 部署资源类型。示例值：`clb`
    pub resource_type: Option<String>,
}

/// 上传更新托管记录。
///
/// 被 `DescribeHostUploadUpdateRecordDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployRecord {
    /// 总数。示例值：`1`
    pub total_count: Option<u64>,
    /// 成功总数。示例值：`1`
    pub success_total_count: Option<u64>,
    /// 失败总数。示例值：`0`
    pub failed_total_count: Option<u64>,
    /// 部署中总数。示例值：`0`
    pub running_total_count: Option<u64>,
    /// 部署记录类型 0 为部署，1 为回滚。示例值：`0`
    pub r#type: Option<u64>,
    /// 部署记录详情列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub record_detail_list: Vec<DeployRecordList>,
    /// 托管资源部署状态：0 等待部署，1 部署成功，2 部署失败 3 部署中，4 回滚成功，5 回滚失败。示例值：`1`
    pub status: Option<u64>,
    /// 托管资源创建时间。示例值：`2025-07-16 08:05:41`
    pub create_time: Option<String>,
    /// 待部署总数。示例值：`0`
    pub pending_total_count: Option<u64>,
}

/// 按资源类型分组的部署记录。
///
/// 被 `DescribeHostUploadUpdateRecordDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeployRecordList {
    /// 部署资源类型。示例值：`clb`
    pub resource_type: Option<String>,
    /// 部署资源详情列表。注意：此字段可能返回 null，表示取不到有效值。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub list: Vec<DeployRecordItem>,
    /// 该部署资源总数。示例值：`1`
    pub total_count: Option<u64>,
}

/// 证书更新记录。
///
/// 被 `DescribeHostUpdateRecord` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateRecordInfo {
    /// 记录 ID。示例值：`178837`
    pub id: Option<u64>,
    /// 新证书 ID。示例值：`hey**heh`
    pub cert_id: Option<String>,
    /// 原证书 ID。示例值：`hesy*8he`
    pub old_cert_id: Option<String>,
    /// 部署资源类型列表。示例值：`["CLB"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resource_types: Vec<String>,
    /// 部署地域列表。示例值：`["ap-guangzhou"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub regions: Vec<String>,
    /// 部署状态。示例值：`0`
    pub status: Option<u64>,
    /// 部署时间。示例值：`2018-09-10 12:00:00`
    pub create_time: Option<String>,
    /// 最后一次更新时间。示例值：`2018-09-10 12:00:00`
    pub update_time: Option<String>,
}

/// 上传更新记录。
///
/// 被 `DescribeHostUploadUpdateRecord` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UploadUpdateRecordInfo {
    /// 记录 ID。示例值：`178837`
    pub id: Option<u64>,
    /// 原证书 ID。示例值：`hesy*8he`
    pub old_cert_id: Option<String>,
    /// 部署资源类型列表。示例值：`["CLB"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub resource_types: Vec<String>,
    /// 部署状态。示例值：`0`
    pub status: Option<u64>,
    /// 部署时间。示例值：`2018-09-10 12:00:00`
    pub create_time: Option<String>,
    /// 最后一次更新时间。示例值：`2018-09-10 12:00:00`
    pub update_time: Option<String>,
}

/// 证书更新记录详情。
///
/// 被 `DescribeHostUpdateRecordDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateRecordDetail {
    /// 更新详情记录 id。示例值：`178383`
    pub id: Option<u64>,
    /// 新旧证书更新 - 新证书 ID。示例值：`heysh**heh`
    pub cert_id: Option<String>,
    /// 新旧证书更新 - 旧证书 ID。示例值：`hens*8hsh`
    pub old_cert_id: Option<String>,
    /// 部署域名列表。注意：此字段可能返回 null，表示取不到有效值。示例值：`["www.hhh**.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub domains: Vec<String>,
    /// 新旧证书更新云资源的云资源类型。示例值：`clb`
    pub resource_type: Option<String>,
    /// 部署地域。注意：此字段可能返回 null，表示取不到有效值。示例值：`ap-guangzhou`
    pub region: Option<String>,
    /// 部署状态，取值范围：0：待部署 1：部署成功 2：部署失败 3：部署中 4：回滚成功 5：回滚失败 6：无资源，无需部署。示例值：`0`
    pub status: Option<u64>,
    /// 部署错误信息。注意：此字段可能返回 null，表示取不到有效值。示例值：`no region`
    pub error_msg: Option<String>,
    /// 部署时间。示例值：`2018-09-10 12:00:00`
    pub create_time: Option<String>,
    /// 最后一次更新时间。示例值：`2018-09-10 12:00:00`
    pub update_time: Option<String>,
    /// 部署实例 ID。注意：此字段可能返回 null，表示取不到有效值。示例值：`cls-*`
    pub instance_id: Option<String>,
    /// 部署实例名称。注意：此字段可能返回 null，表示取不到有效值。示例值：`zrh`
    pub instance_name: Option<String>,
    /// 部署监听器 ID（CLB 专用）。注意：此字段可能返回 null，表示取不到有效值。示例值：`lbl-****`
    pub listener_id: Option<String>,
    /// 部署监听器名称（CLB 专用）。注意：此字段可能返回 null，表示取不到有效值。示例值：`zrh`
    pub listener_name: Option<String>,
    /// 协议。注意：此字段可能返回 null，表示取不到有效值。示例值：`https`
    pub protocol: Option<String>,
    /// 是否开启 SNI（CLB 专用）。注意：此字段可能返回 null，表示取不到有效值。示例值：`1`
    pub sni_switch: Option<u64>,
    /// bucket 名称（COS 专用）。注意：此字段可能返回 null，表示取不到有效值。示例值：`cos-****`
    pub bucket: Option<String>,
    /// 端口。注意：此字段可能返回 null，表示取不到有效值。示例值：`90`
    pub port: Option<u64>,
    /// 命名空间（TKE 专用）。注意：此字段可能返回 null，表示取不到有效值。示例值：`tke-***`
    pub namespace: Option<String>,
    /// secret 名称（TKE 专用）。注意：此字段可能返回 null，表示取不到有效值。示例值：`secret-***`
    pub secret_name: Option<String>,
    /// 环境 ID。示例值：`lowcode-1gvf5xts7*`
    pub env_id: Option<String>,
    /// TCB 部署类型。示例值：`product`
    #[serde(rename = "TCBType")]
    pub tcb_type: Option<String>,
    /// 监听器 Url(clb 专属)。示例值：`/zrh`
    pub url: Option<String>,
    /// 新证书加密算法。示例值：`RSA`
    pub algorithm: Option<String>,
    /// 旧证书加密算法。示例值：`RSA`
    pub old_algorithm: Option<String>,
    /// 实例状态，不同云产品状态不一样。示例值：`HEALTHY`
    pub instance_status: Option<String>,
    /// 监听器状态。示例值：`ACTIVE`
    pub listener_status: Option<String>,
}

/// 按资源类型分组的证书更新记录详情。
///
/// 被 `DescribeHostUpdateRecordDetail` 引用。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct UpdateRecordDetails {
    /// 新旧证书更新云资源的云资源类型。示例值：`clb`
    pub resource_type: Option<String>,
    /// 该云资源更新详情。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub list: Vec<UpdateRecordDetail>,
    /// 该云资源更新资源总数。示例值：`10`
    pub total_count: Option<u64>,
}
