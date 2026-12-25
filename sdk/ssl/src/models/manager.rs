//! 其他接口 — 请求 / 响应。
//!
//! 官方文档：<https://cloud.tencent.com/document/product/400/41681>

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DeleteManagerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52674>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteManagerRequest {
    /// 管理人 ID。示例值：`677838`
    pub manager_id: u64,
}

/// `DeleteManagerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52674>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DeleteManagerResponse {
    /// 管理人 ID。示例值：`7377`
    pub manager_id: Option<u64>,
}

/// `DescribeCompaniesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/90375>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCompaniesRequest {
    /// 分页偏移量，默认值为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 分页每页限制数，默认值为 0，最大值 1000。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 公司 ID。示例值：`17633`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_id: Option<u64>,
}

/// `DescribeCompaniesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/90375>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCompaniesResponse {
    /// 公司列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub companies: Vec<CompanyInfo>,
    /// 公司总数。示例值：`1`
    pub total_count: Option<u64>,
}

/// `DescribeManagerDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52673>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeManagerDetailRequest {
    /// 管理人 ID，可以从 describeManagers 接口获得。示例值：`17939`
    pub manager_id: u64,
}

/// `DescribeManagerDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52673>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeManagerDetailResponse {
    /// 管理人姓名。示例值：`luke`
    pub manager_first_name: Option<String>,
    /// 管理人邮箱。示例值：`666@qq.com`
    pub manager_mail: Option<String>,
    /// 联系人姓名。示例值：`luke`
    pub contact_first_name: Option<String>,
    /// 管理人姓名。示例值：`luke`
    pub manager_last_name: Option<String>,
    /// 联系人职位。示例值：`boss`
    pub contact_position: Option<String>,
    /// 管理人职位。示例值：`boss`
    pub manager_position: Option<String>,
    /// 核验通过时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2017-09-05 00:00:00`
    pub verify_time: Option<String>,
    /// 创建时间。示例值：`2017-09-04 00:00:00`
    pub create_time: Option<String>,
    /// 核验过期时间。注意：此字段可能返回 null，表示取不到有效值。示例值：`2017-09-09 00:00:00`
    pub expire_time: Option<String>,
    /// 联系人姓名。示例值：`luke`
    pub contact_last_name: Option<String>,
    /// 管理人电话。示例值：`188666`
    pub manager_phone: Option<String>,
    /// 联系人电话。示例值：`188666`
    pub contact_phone: Option<String>,
    /// 联系人邮箱。示例值：`666@qq.com`
    pub contact_mail: Option<String>,
    /// 管理人所属部门。示例值：`it`
    pub manager_department: Option<String>,
    /// 管理人所属公司信息。
    pub company_info: Option<CompanyInfo>,
    /// 管理人公司 ID。示例值：`187383`
    pub company_id: Option<u64>,
    /// 管理人 ID。示例值：`17838`
    pub manager_id: Option<u64>,
    /// 审核状态详细信息。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub status_info: Vec<ManagerStatusInfo>,
    /// 管理员证件类型，SFZ 代表身份证，HZ 代表护照。示例值：`SFZ`
    pub manager_id_type: Option<String>,
    /// 管理员证件号码。
    pub manager_id_number: Option<String>,
    /// 联系人证件类型，SFZ 代表身份证，HZ 代表护照。示例值：`SFZ`
    pub contact_id_type: Option<String>,
    /// 联系人证件号码。
    pub contact_id_number: Option<String>,
}

/// `DescribeManagersRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52672>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeManagersRequest {
    /// 公司 ID，可以从 DescribeCompanies 接口获取。示例值：`12`
    pub company_id: u64,
    /// 分页偏移量，如果不传默认值为 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 分页每页数量，如果不传默认值为 10，最大值为 1000。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 管理人姓名（将废弃），请使用 SearchKey。示例值：`腾讯`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub manager_name: Option<String>,
    /// 模糊查询管理人邮箱（将废弃），请使用 SearchKey。示例值：`tencent@tencent.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub manager_mail: Option<String>,
    /// 根据管理人状态进行筛选，取值有 `none` 未提交审核、`audit` 亚信审核中、`CAaudit` CA 审核中、`ok` 已审核、`invalid` 审核失败、`expiring` 即将过期、`expired` 已过期。示例值：`audit`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 根据这样的格式:管理人姓|管理人名|邮箱|部门，进行精准匹配。示例值：`luke|sky|tencent@tencent.com|开发一部`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub search_key: Option<String>,
}

/// `DescribeManagersResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52672>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeManagersResponse {
    /// 公司管理人列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub managers: Vec<ManagerInfo>,
    /// 公司管理人总数。示例值：`10`
    pub total_count: Option<u64>,
}

/// `DescribePackagesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/81519>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribePackagesRequest {
    /// 偏移量，默认 0。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 限制数目，默认 20。示例值：`20`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 按状态筛选。状态值包括 usable(可用)，used(已用)，expired(已过期)，refund(已退款)。示例值：`refund`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub status: Option<String>,
    /// 按过期时间升序或降序排列，可选值为 asc(升序) 和 desc(降序)。示例值：`asc`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub expire_time: Option<String>,
    /// 按权益包 ID 搜索。示例值：`X22080117530008`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub package_id: Option<String>,
    /// 按权益包类型搜索。类型包括：ssl_100(证书批量权益 100 点)，ssl_500(证书批量权益 500 点），ssl_2000(证书批量权益 2000 点）。示例值：`ssl_100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub r#type: Option<String>,
    /// 子产品编号。示例值：`10078`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u64>,
}

/// `DescribePackagesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/81519>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribePackagesResponse {
    /// 权益包列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub packages: Vec<PackageInfo>,
    /// 总条数。示例值：`10`
    pub total_count: Option<u64>,
    /// 权益点总余额。示例值：`10`
    pub total_balance: Option<u64>,
}

/// `SubmitAuditManagerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52671>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SubmitAuditManagerRequest {
    /// 管理人 ID。示例值：`17839`
    pub manager_id: u64,
}

/// `SubmitAuditManagerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52671>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SubmitAuditManagerResponse {
    /// 管理人 ID。示例值：`17839`
    pub manager_id: Option<u64>,
}

/// `VerifyManagerRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52670>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct VerifyManagerRequest {
    /// 管理人 ID。示例值：`23`
    pub manager_id: u64,
}

/// `VerifyManagerResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/52670>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VerifyManagerResponse {
    /// 管理人 ID。示例值：`23`
    pub manager_id: Option<u64>,
}

/// `CreateCertificateByPackageRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/93094>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCertificateByPackageRequest {
    /// 证书产品 PID。示例值：`1022451`
    pub product_pid: u64,
    /// 要消耗的权益包 ID。示例值：`["Z21120315430001"]`
    #[builder(into)]
    pub package_ids: Vec<String>,
    /// 证书域名数量。示例值：`4`
    #[builder(into)]
    pub domain_count: String,
    /// 多年期证书年限。示例值：`2`
    pub period: u64,
    /// 要续费的原证书 ID（续费时填写）。示例值：`heh**hsh`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub old_certificate_id: Option<String>,
    /// 续费时 CSR 生成方式（original、upload、online）。示例值：`original`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_gen_csr_method: Option<String>,
    /// 续费时选择上传 CSR 时填写 CSR。示例值：`CSR`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_csr: Option<String>,
    /// 续费证书 CSR 的算法类型：RSA、ECC、SM2。示例值：`RSA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_algorithm_type: Option<String>,
    /// 续费证书 CSR 的算法参数: 2048、4096、prime256v1。示例值：`2048`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub renew_algorithm_param: Option<String>,
    /// 项目 ID。示例值：`6737992`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u64>,
    /// 标签。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tags>>,
    /// 续费证书的私钥密码。敏感字段，受 [`SecretString`] 保护。示例值：`hehy**hwhwh`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub renew_key_pass: Option<SecretString>,
    /// 批量购买证书时预填写的域名。示例值：`a.com,b.com,c.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain_names: Option<String>,
    /// 批量购买证书数量。示例值：`2`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_count: Option<u64>,
    /// 预填写的管理人 ID。示例值：`197382`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager_id: Option<u64>,
    /// 预填写的公司 ID。示例值：`6782`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_id: Option<u64>,
    /// 验证方式。示例值：`DNS`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub verify_type: Option<String>,
    /// 询价参数。示例值：`sv_ssl_cost_cfca_ca_ev`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub price_key: Option<String>,
}

/// `CreateCertificateByPackageResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/93094>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCertificateByPackageResponse {
    /// 证书 ID。示例值：`hes**hww`
    pub certificate_id: Option<String>,
    /// 批量购买证书时返回多个证书 ID。示例值：`["heh*jwj","hehsj"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub certificate_ids: Vec<String>,
}
