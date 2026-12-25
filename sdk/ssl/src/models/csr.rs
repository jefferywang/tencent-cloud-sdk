//! CSR 相关接口 — 请求 / 响应。
//!
//! 官方文档：<https://cloud.tencent.com/document/product/400/41681>

use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `BatchDeleteCSRRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140466>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct BatchDeleteCSRRequest {
    /// 要删除的 CSR Id 标识。最多 100 个。示例值：`[6737973,8839494]`
    #[serde(rename = "CSRIds")]
    #[builder(into)]
    pub csr_ids: Vec<u64>,
}

/// `BatchDeleteCSRResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140466>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct BatchDeleteCSRResponse {
    /// 成功删除的 CSR ID 标识。示例值：`[6737973,8839494]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub success: Vec<u64>,
}

/// `CreateCSRRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140465>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateCSRRequest {
    /// 域名。示例值：`www.***.com`
    #[builder(into)]
    pub domain: String,
    /// 企业/单位名称。示例值：`Huawei`
    #[builder(into)]
    pub organization: String,
    /// 部门。示例值：`IT`
    #[builder(into)]
    pub department: String,
    /// 邮箱。示例值：`hhh@qq.com`
    #[builder(into)]
    pub email: String,
    /// 省份。示例值：`Hunan`
    #[builder(into)]
    pub province: String,
    /// 城市。示例值：`Changsha`
    #[builder(into)]
    pub city: String,
    /// 符合 ISO 3166 标准的国家或地域代码。如: CN、US。示例值：`China`
    #[builder(into)]
    pub country: String,
    /// 加密算法，支持 RSA 及 ECC。示例值：`RSA`
    #[builder(into)]
    pub encrypt_algo: String,
    /// 密钥参数，RSA 仅支持 2048、4096。ECC 仅支持 prime256v1。示例值：`2048`
    #[builder(into)]
    pub key_parameter: String,
    /// 是否生成 CSR 内容。生成 CSR 内容后，此 CSR 记录不再支持修改。示例值：`true`
    pub generate: bool,
    /// 私钥密码。敏感字段，受 [`SecretString`] 保护。示例值：`hey**hsh`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub key_password: Option<SecretString>,
    /// 备注。示例值：`hello`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 标签列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub tags: Option<Vec<Tags>>,
    /// SAN 域名。示例值：`["zrhh.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subject_alt_name: Option<Vec<String>>,
}

/// `CreateCSRResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140465>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateCSRResponse {
    /// CSR ID 标识。示例值：`746378`
    pub id: Option<u64>,
}

/// `DescribeCSRRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140464>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCSRRequest {
    /// CSR ID 标识。示例值：`17993`
    #[serde(rename = "CSRId")]
    pub csr_id: u64,
}

/// `DescribeCSRResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140464>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCSRResponse {
    /// CSR Id 标识。示例值：`17993`
    pub id: Option<u64>,
    /// 账号。示例值：`100017155920`
    pub owner_uin: Option<String>,
    /// 域名。示例值：`www.***.com`
    pub domain: Option<String>,
    /// 企业/单位名称。示例值：`Tencent`
    pub organization: Option<String>,
    /// 部门。示例值：`It`
    pub department: Option<String>,
    /// 邮箱。示例值：`jjjj@qq.com`
    pub email: Option<String>,
    /// 省份。示例值：`Hunan`
    pub province: Option<String>,
    /// 城市。示例值：`Changsha`
    pub city: Option<String>,
    /// 国家。示例值：`China`
    pub country: Option<String>,
    /// 密钥算法。示例值：`RSA`
    pub encrypt_algo: Option<String>,
    /// 算法参数。示例值：`2048`
    pub key_parameter: Option<String>,
    /// 备注。示例值：`hellp`
    pub remarks: Option<String>,
    /// 状态。示例值：`1`
    pub status: Option<u64>,
    /// 私钥密码。注意：此字段可能返回 null，表示取不到有效值。敏感字段，受 [`SecretString`] 保护。示例值：`password`
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub key_password: Option<SecretString>,
    /// 创建时间。示例值：`2024-11-27 00:00:00`
    pub create_time: Option<String>,
    /// CSR 内容。注意：此字段可能返回 null，表示取不到有效值。示例值：`csr content`
    #[serde(rename = "CSR")]
    pub csr: Option<String>,
    /// 私钥内容。注意：此字段可能返回 null，表示取不到有效值。敏感字段，受 [`SecretString`] 保护。示例值：`----PrivateKey`
    #[serde(serialize_with = "tencent_cloud_common::serialize_option_secret")]
    pub private_key: Option<SecretString>,
    /// SAN 域名。示例值：`["zrhh.com"]`
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub subject_alt_name: Vec<String>,
}

/// `DescribeCSRSetRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140463>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCSRSetRequest {
    /// 每页数量，默认 10。最大 100。示例值：`0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 分页偏移量，从 0 开始。示例值：`10`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 使用域名过滤。示例值：`www.hhh.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 使用加密算法过滤。示例值：`RSA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encrypt_algo: Option<String>,
}

/// `DescribeCSRSetResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140463>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCSRSetResponse {
    /// 总数量。示例值：`10`
    pub total: Option<u64>,
    /// 列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub set: Vec<CSRItem>,
}

/// `ModifyCSRRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140462>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ModifyCSRRequest {
    /// CSR ID 标识。示例值：`17993`
    #[serde(rename = "CSRId")]
    pub csr_id: u64,
    /// 是否生成 CSR 内容。生成 CSR 内容后，此 CSR 记录不再支持修改。示例值：`true`
    pub generate: bool,
    /// 域名。示例值：`www.**.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub domain: Option<String>,
    /// 企业/单位名称。示例值：`Tencent`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub organization: Option<String>,
    /// 部门。示例值：`it`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub department: Option<String>,
    /// 邮箱。示例值：`172@qq.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub email: Option<String>,
    /// 省份。示例值：`hunan`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub province: Option<String>,
    /// 城市。示例值：`changsha`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub city: Option<String>,
    /// 国家。示例值：`china`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub country: Option<String>,
    /// 加密算法，支持 RSA 及 ECC。示例值：`RSA`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub encrypt_algo: Option<String>,
    /// 密钥参数，RSA 仅支持 2048、4096。ECC 仅支持 prime256v1。示例值：`2048`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub key_parameter: Option<String>,
    /// 备注。示例值：`hello`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub remark: Option<String>,
    /// 私钥密码。敏感字段，受 [`SecretString`] 保护。示例值：`hey**jsj`
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "tencent_cloud_common::serialize_option_secret"
    )]
    #[builder(into)]
    pub key_password: Option<SecretString>,
    /// SAN 域名。示例值：`["zrhh.com"]`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub subject_alt_name: Option<Vec<String>>,
}

/// `ModifyCSRResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/400/140462>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ModifyCSRResponse {
    /// CSR ID 标识。示例值：`17364`
    pub id: Option<u64>,
}
