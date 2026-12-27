use bon::Builder;
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use tencent_cloud_common::GetClientToken;

pub use crate::types::*;

fn skip_empty_str(v: &Option<String>) -> bool {
    v.as_ref().is_none_or(|s| s.is_empty())
}

// ============================================================================
// GenerateRandom
// ============================================================================

/// 随机数生成请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/38693>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GenerateRandomRequest {
    /// 生成的随机数长度，取值范围 1–1024。示例值：`16`
    pub number_of_bytes: i64,
}

/// 随机数生成返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/38693>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GenerateRandomResponse {
    /// 随机数明文（Base64）。可用 [`GenerateRandomResponse::plaintext_bytes`] 解码。
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plaintext: SecretString,
}

// ============================================================================
// UnbindCloudResource / BindCloudResource
// ============================================================================

/// 解绑 CMK 与云资源关联请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/46917>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UnbindCloudResourceRequest {
    /// CMK ID。示例值：`"23e80852-1e38-11e9-b129-5cb9019b4b01"`
    #[builder(into)]
    pub key_id: String,
    /// 云产品唯一标识。示例值：`"ssm"`
    #[builder(into)]
    pub product_id: String,
    /// 资源 / 实例 ID。示例值：`"resourceId"`
    #[builder(into)]
    pub resource_id: String,
}

/// 绑定密钥和云产品资源请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/46918>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct BindCloudResourceRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 云产品唯一标识
    #[builder(into)]
    pub product_id: String,
    /// 资源 / 实例 ID
    #[builder(into)]
    pub resource_id: String,
}

// ============================================================================
// DataKey：名称 / 描述 / 删除计划
// ============================================================================

/// 修改数据密钥名称请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120148>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateDataKeyNameRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// 数据密钥名称
    #[builder(into)]
    pub data_key_name: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 修改数据密钥描述请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120149>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateDataKeyDescriptionRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// 描述，最大 100 字节
    #[builder(into)]
    pub description: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 计划删除数据密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120150>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ScheduleDataKeyDeletionRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// 计划删除等待天数，区间 `[7, 30]`
    pub pending_window_in_days: i64,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 计划删除数据密钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120150>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ScheduleDataKeyDeletionResponse {
    /// 计划删除执行时间（Unix 时间戳）
    pub deletion_date: i64,
    /// 被计划删除的数据密钥 ID
    pub data_key_id: String,
}

/// 取消计划删除数据密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120162>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelDataKeyDeletionRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 取消计划删除数据密钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120162>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CancelDataKeyDeletionResponse {
    /// 数据密钥 ID
    pub data_key_id: String,
}

// ============================================================================
// DataKey：列表 / 详情 / 导入 / 明文密文
// ============================================================================

/// 获取数据密钥列表请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120151>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ListDataKeysRequest {
    /// 偏移量，缺省 `0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 本次最多返回条数，缺省 `10`，最大 `200`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// `0` 用户自建，`1` 云产品自动创建
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<i64>,
    /// HSM 集群 ID
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub hsm_cluster_id: Option<String>,
}

/// 获取数据密钥列表返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120151>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ListDataKeysResponse {
    /// 数据密钥 ID 列表
    pub data_keys: Vec<DataKey>,
    /// 总数
    pub total_count: u64,
}

/// 获取数据密钥列表详情请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120152>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ListDataKeyDetailRequest {
    /// 偏移量，缺省 `0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 本次最多返回条数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// `0` 用户自建，`1` 云产品自动创建
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<i64>,
    /// `0` 降序，`1` 升序
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_type: Option<i64>,
    /// `0` 全部 / `1` Enabled / `2` Disabled / `3` PendingDelete
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_state: Option<i64>,
    /// 按 DataKeyId 或 DataKeyName 模糊匹配
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub search_key_alias: Option<String>,
    /// `TENCENT_KMS` / `EXTERNAL` / `ALL`
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub origin: Option<String>,
    /// HSM 集群 ID
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub hsm_cluster_id: Option<String>,
    /// 根密钥 ID
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub key_id: Option<String>,
    /// 数据密钥长度
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_key_len: Option<i64>,
    /// 标签过滤条件
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tag_filters: Vec<TagFilter>,
    /// 可信服务成员账号列表
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub member_accounts: Vec<MemberAccount>,
}

/// 获取数据密钥列表详情返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120152>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ListDataKeyDetailResponse {
    /// 属性列表
    pub data_key_metadatas: Vec<DataKeyMetadata>,
    /// 总数
    pub total_count: u64,
}

/// 导入数据密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120153>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportDataKeyRequest {
    /// 数据密钥名称
    #[builder(into)]
    pub data_key_name: String,
    /// 明文或密文材料（明文需 Base64）
    #[builder(into)]
    pub import_key_material: String,
    /// `1` 密文导入，`2` 明文导入
    pub import_type: i64,
    /// 描述
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub description: Option<String>,
    /// 明文导入时必填；密文导入时可选校验
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub key_id: Option<String>,
    /// HSM 集群 ID
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub hsm_cluster_id: Option<String>,
    /// 标签列表
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tags: Vec<Tag>,
}

/// 导入数据密钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120153>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ImportDataKeyResponse {
    /// CMK ID
    pub key_id: String,
    /// DataKey ID
    pub data_key_id: String,
    /// 标签操作返回码：`0` 成功 / `1` 内部错误 / `2` 业务错误
    pub tag_code: i64,
    /// 标签操作返回信息
    pub tag_msg: String,
}

/// 获取数据密钥明文请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120154>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetDataKeyPlaintextRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// PEM 公钥，用于加密返回的 Plaintext；空则不加密
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_public_key: Option<String>,
    /// 非对称算法，默认 `SM2`
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_algorithm: Option<String>,
}

/// 获取数据密钥明文返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120154>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetDataKeyPlaintextResponse {
    /// Base64 明文，或用公钥加密后的 Base64 密文
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plaintext: SecretString,
}

/// 下载数据密钥密文请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120155>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetDataKeyCiphertextBlobRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 下载数据密钥密文返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120155>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetDataKeyCiphertextBlobResponse {
    /// 数据密钥密文
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext_blob: SecretString,
}

/// 批量启用数据密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120156>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableDataKeysRequest {
    /// DataKey ID 列表，最多 100
    pub data_key_ids: Vec<String>,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 启用数据密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120157>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableDataKeyRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 批量禁用数据密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120158>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableDataKeysRequest {
    /// DataKey ID 列表，最多 100
    pub data_key_ids: Vec<String>,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 禁用数据密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120159>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableDataKeyRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 批量获取数据密钥详情请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120160>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDataKeysRequest {
    /// DataKey ID 列表，最多 100
    pub data_key_ids: Vec<String>,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 批量获取数据密钥详情返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120160>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDataKeysResponse {
    /// 属性列表
    pub data_key_metadatas: Vec<DataKeyMetadata>,
}

/// 获取数据密钥详情请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120161>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeDataKeyRequest {
    /// 数据密钥 ID
    #[builder(into)]
    pub data_key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 获取数据密钥详情返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/120161>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeDataKeyResponse {
    /// 数据密钥属性
    pub data_key_metadata: DataKeyMetadata,
}

// ============================================================================
// CMK 密钥材料导入
// ============================================================================

/// 导入密钥材料请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/38496>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ImportKeyMaterialRequest {
    /// `GetParametersForImport` 返回的公钥加密后的密钥材料（Base64）
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub encrypted_key_material: SecretString,
    /// 导入令牌
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub import_token: SecretString,
    /// 目标 EXTERNAL CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 材料过期 Unix 时间戳；`0` 或不填表示不过期
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<i64>,
}

/// 获取导入 CMK 材料参数请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/38497>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetParametersForImportRequest {
    /// EXTERNAL 类型 CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 加密算法：`RSAES_PKCS1_V1_5` / `RSAES_OAEP_SHA_1` / `RSAES_OAEP_SHA_256`
    #[builder(into)]
    pub wrapping_algorithm: String,
    /// 密钥规格，目前仅 `RSA_2048`
    #[builder(into)]
    pub wrapping_key_spec: String,
}

/// 获取导入 CMK 材料参数返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/38497>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetParametersForImportResponse {
    /// CMK ID
    pub key_id: String,
    /// 导入令牌
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub import_token: SecretString,
    /// 用于加密材料的 RSA 公钥（Base64）
    pub public_key: String,
    /// Token / 公钥有效期（Unix 时间戳）
    pub parameters_valid_to: i64,
}

/// 删除导入的密钥材料请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/38498>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteImportedKeyMaterialRequest {
    /// EXTERNAL CMK ID
    #[builder(into)]
    pub key_id: String,
}

// ============================================================================
// CMK：轮转 / 描述 / 别名 / 重加密 / 列表
// ============================================================================

/// 立即轮转密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/135527>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct RotateKeyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 立即轮转密钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/135527>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RotateKeyResponse {
    /// 轮转任务 ID
    pub task_id: String,
}

/// 修改主密钥描述请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34412>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateKeyDescriptionRequest {
    /// 新描述，最大 1024 字节
    #[builder(into)]
    pub description: String,
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 修改别名请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34413>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct UpdateAliasRequest {
    /// 新别名，1–60 个字符或数字
    #[builder(into)]
    pub alias: String,
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 密文刷新（重加密）请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34414>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ReEncryptRequest {
    /// 需要重新加密的密文
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext_blob: SecretString,
    /// 目标 CMK；空则使用原 CMK
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub destination_key_id: Option<String>,
    /// 原密文 EncryptionContext JSON
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub source_encryption_context: Option<String>,
    /// 新密文 EncryptionContext JSON
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub destination_encryption_context: Option<String>,
}

/// 密文刷新返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34414>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ReEncryptResponse {
    /// 重新加密后的密文
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext_blob: SecretString,
    /// 使用的目标 CMK
    pub key_id: String,
    /// 原密文使用的 CMK
    pub source_key_id: String,
    /// `true` 表示已实际重加密
    pub re_encrypted: bool,
}

/// 获取主密钥列表请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34415>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ListKeysRequest {
    /// 偏移量，缺省 `0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 本次最多返回条数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// `0` 用户自建，`1` 云产品自动创建
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<i64>,
    /// HSM 集群 ID
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub hsm_cluster_id: Option<String>,
}

/// 获取主密钥列表返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34415>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ListKeysResponse {
    /// CMK ID 列表
    pub keys: Vec<Key>,
    /// 总数
    pub total_count: u64,
}

/// 获取主密钥列表详情请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34416>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ListKeyDetailRequest {
    /// 偏移量，缺省 `0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 本次最多返回条数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// `0` 用户自建，`1` 云产品自动创建
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<i64>,
    /// `0` 降序，`1` 升序
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_type: Option<i64>,
    /// `0` 全部 / `1` Enabled / `2` Disabled / `3` PendingDelete / `4` PendingImport / `5` Archived
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_state: Option<i64>,
    /// 按密钥 ID 或别名模糊匹配
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub search_key_alias: Option<String>,
    /// `TENCENT_KMS` / `EXTERNAL` / `ALL`
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub origin: Option<String>,
    /// 密钥用途
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub key_usage: Option<String>,
    /// 标签过滤条件
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tag_filters: Vec<TagFilter>,
    /// HSM 集群 ID
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub hsm_cluster_id: Option<String>,
    /// 可信服务成员账号列表
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub member_accounts: Vec<MemberAccount>,
}

/// 获取主密钥列表详情返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34416>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ListKeyDetailResponse {
    /// 总数
    pub total_count: u64,
    /// CMK 属性列表
    pub key_metadatas: Vec<KeyMetadata>,
}

// ============================================================================
// 归档 / 服务状态 / 轮换查询
// ============================================================================

/// 取消密钥归档请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/47984>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelKeyArchiveRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 密钥归档请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/47985>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ArchiveKeyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 查询服务状态请求（无业务参数）
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34417>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetServiceStatusRequest {}

/// 查询服务状态返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34417>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetServiceStatusResponse {
    /// KMS 是否已开通
    pub service_enabled: bool,
    /// `0` 未购买 / `1` 正常 / `2` 欠费停服 / `3` 资源释放
    pub invalid_type: i64,
    /// `0` 普通版，`1` 旗舰版
    pub user_level: i64,
    /// 旗舰版到期时间（Unix 时间戳）
    pub pro_expire_time: i64,
    /// 旗舰版自动续费：`0` 否，`1` 是
    pub pro_renew_flag: i64,
    /// 旗舰版购买记录 ID
    pub pro_resource_id: String,
    /// 是否开通托管版
    #[serde(rename = "ExclusiveVSMEnabled")]
    pub exclusive_vsm_enabled: bool,
    /// 是否开通独享版
    #[serde(rename = "ExclusiveHSMEnabled")]
    pub exclusive_hsm_enabled: bool,
    /// 订阅信息
    pub subscription_info: String,
    /// 用户密钥使用数量
    pub cmk_user_count: i64,
    /// 用户密钥规格数量
    pub cmk_limit: i64,
    /// 独享集群组
    #[serde(rename = "ExclusiveHSMList")]
    pub exclusive_hsm_list: Vec<ExclusiveHsm>,
    /// 是否支持数据密钥托管
    pub is_allowed_data_key_hosted: bool,
    /// 数据密钥购买额度
    pub data_key_limit: i64,
    /// 数据密钥免费额度
    pub free_data_key_limit: i64,
    /// 已使用数据密钥数量
    pub data_key_used_count: i64,
    /// 同步任务目标地域
    pub sync_task_list: Vec<DestinationSyncConfig>,
    /// 是否支持同步任务
    pub is_allowed_sync: bool,
    /// 当前地域 QPS
    pub qps_limit: i64,
    /// 总 QPS
    pub qps_total_limit: i64,
    /// 各地域 QPS
    pub regions_qps: Vec<RegionQps>,
    /// 资源可用区
    pub resource_zone: i64,
    /// 资源地域
    pub resource_region: i64,
    /// 多账号开通额度
    pub multi_account_limit: i64,
    /// 多账号已启用个数
    pub multi_account_used_count: i64,
    /// 根密钥扩展包数量
    pub cmk_ext_pack_count: i64,
}

/// 查询密钥轮换状态请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34418>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetKeyRotationStatusRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 查询密钥轮换状态返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34418>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetKeyRotationStatusResponse {
    /// 是否已开启密钥轮换
    pub key_rotation_enabled: bool,
}

// ============================================================================
// 加解密 / 数据密钥生成
// ============================================================================

/// 生成数据密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34419>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GenerateDataKeyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// `AES_128` 或 `AES_256`；与 `NumberOfBytes` 至少指定一个
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub key_spec: Option<String>,
    /// DataKey 长度（字节），1–1024；与 `KeySpec` 同时指定时以此为准
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number_of_bytes: Option<i64>,
    /// EncryptionContext JSON
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_context: Option<String>,
    /// PEM 公钥，用于加密返回的 Plaintext
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_public_key: Option<String>,
    /// 非对称算法，默认 `SM2`
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_algorithm: Option<String>,
    /// `1` KMS 托管，`0` 不托管
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_hosted_by_kms: Option<i64>,
    /// 托管时必填
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub data_key_name: Option<String>,
    /// 描述
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub description: Option<String>,
    /// HSM 集群 ID
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub hsm_cluster_id: Option<String>,
    /// 标签列表
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tags: Vec<Tag>,
}

/// 生成数据密钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34419>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GenerateDataKeyResponse {
    /// CMK ID
    pub key_id: String,
    /// Base64 明文，或公钥加密后的密文
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plaintext: SecretString,
    /// 加密后的 DataKey 密文
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext_blob: SecretString,
    /// KMS 托管时返回的 DataKey ID
    pub data_key_id: String,
    /// 标签操作返回码
    pub tag_code: i64,
    /// 标签操作返回信息
    pub tag_msg: String,
}

/// 加密请求（明文最大 4KB，需 Base64）
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34420>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EncryptRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// Base64 明文
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plaintext: SecretString,
    /// EncryptionContext JSON
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_context: Option<String>,
}

/// 加密返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34420>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EncryptResponse {
    /// 打包了密钥信息的密文（Base64）
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext_blob: SecretString,
    /// 使用的 CMK ID
    pub key_id: String,
}

/// 后量子密码算法加密请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/90741>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PostQuantumCryptoEncryptRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// Base64 明文（官方字段名为 `PlainText`）
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plain_text: SecretString,
}

/// 后量子密码算法加密返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/90741>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PostQuantumCryptoEncryptResponse {
    /// 密文（Base64）
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext_blob: SecretString,
    /// 使用的 CMK ID
    pub key_id: String,
}

/// 后量子密码算法解密请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/90742>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PostQuantumCryptoDecryptRequest {
    /// 待解密密文
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext_blob: SecretString,
    /// PEM 公钥，用于加密返回的明文
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_public_key: Option<String>,
    /// 非对称算法
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_algorithm: Option<String>,
}

/// 后量子密码算法解密返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/90742>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PostQuantumCryptoDecryptResponse {
    /// CMK ID
    pub key_id: String,
    /// Base64 明文（官方字段名为 `PlainText`）
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plain_text: SecretString,
}

/// 解密请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34429>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DecryptRequest {
    /// 待解密密文
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext_blob: SecretString,
    /// EncryptionContext JSON
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_context: Option<String>,
    /// PEM 公钥，用于加密返回的明文
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_public_key: Option<String>,
    /// 非对称算法
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub encryption_algorithm: Option<String>,
}

/// 解密返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34429>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DecryptResponse {
    /// CMK ID
    pub key_id: String,
    /// Base64 明文，或公钥加密后的密文
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plaintext: SecretString,
}

// ============================================================================
// CMK 启用 / 禁用 / 轮换开关
// ============================================================================

/// 批量启用主密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34421>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableKeysRequest {
    /// CMK ID 列表，最多 100
    pub key_ids: Vec<String>,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 启用主密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34423>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableKeyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 开启密钥轮换请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34422>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableKeyRotationRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 轮转周期（天），`7`–`365`，默认 `365`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotate_days: Option<i64>,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 批量禁用主密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34424>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableKeysRequest {
    /// CMK ID 列表，最多 100
    pub key_ids: Vec<String>,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 禁用主密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34426>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableKeyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 禁止密钥轮换请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34425>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableKeyRotationRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

// ============================================================================
// CMK：创建 / 查询 / 计划删除 / 算法与地域
// ============================================================================

/// 获取多个主密钥属性请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34427>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKeysRequest {
    /// CMK ID 列表，最多 100
    pub key_ids: Vec<String>,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 获取多个主密钥属性返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34427>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeKeysResponse {
    /// 属性列表
    pub key_metadatas: Vec<KeyMetadata>,
}

/// 获取主密钥属性请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34428>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeKeyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 获取主密钥属性返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34428>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeKeyResponse {
    /// 密钥属性
    pub key_metadata: KeyMetadata,
}

/// 创建主密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34430>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateKeyRequest {
    /// 别名，1–60 个字母数字 `-` `_`，不可重复
    #[builder(into)]
    pub alias: String,
    /// 描述
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub description: Option<String>,
    /// 用途，默认 `ENCRYPT_DECRYPT`
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub key_usage: Option<String>,
    /// `1` KMS 创建材料，`2` EXTERNAL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<i64>,
    /// 标签列表
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tags: Vec<Tag>,
    /// HSM 集群 ID
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub hsm_cluster_id: Option<String>,
}

/// 创建主密钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/34430>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateKeyResponse {
    /// CMK ID
    pub key_id: String,
    /// 别名
    pub alias: String,
    /// 创建时间（Unix 时间戳）
    pub create_time: i64,
    /// 描述
    pub description: String,
    /// 状态
    pub key_state: String,
    /// 用途
    pub key_usage: String,
    /// 标签操作返回码
    pub tag_code: i64,
    /// 标签操作返回信息
    pub tag_msg: String,
    /// HSM 集群 ID
    pub hsm_cluster_id: String,
}

/// CMK 计划删除请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/35985>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ScheduleKeyDeletionRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 计划删除等待天数，区间 `[7, 30]`
    pub pending_window_in_days: i64,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// CMK 计划删除返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/35985>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ScheduleKeyDeletionResponse {
    /// 计划删除执行时间（Unix 时间戳）
    pub deletion_date: i64,
    /// 被计划删除的 CMK ID
    pub key_id: String,
}

/// 取消 CMK 计划删除请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/35986>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CancelKeyDeletionRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 可信服务成员账号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_account: Option<MemberAccount>,
}

/// 取消 CMK 计划删除返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/35986>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CancelKeyDeletionResponse {
    /// 被取消删除的 CMK ID
    pub key_id: String,
}

/// 列出当前地域支持的加密方式请求（无业务参数）
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/42143>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ListAlgorithmsRequest {}

/// 列出当前地域支持的加密方式返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/42143>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ListAlgorithmsResponse {
    /// 对称加密算法
    pub symmetric_algorithms: Vec<AlgorithmInfo>,
    /// 非对称加解密算法
    pub asymmetric_algorithms: Vec<AlgorithmInfo>,
    /// 非对称签名验签算法
    pub asymmetric_sign_verify_algorithms: Vec<AlgorithmInfo>,
}

/// 获取可提供 KMS 服务的地域列表请求（无业务参数）
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/47795>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetRegionsRequest {}

/// 获取可提供 KMS 服务的地域列表返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/47795>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetRegionsResponse {
    /// 可用地域，如 `ap-guangzhou`
    pub regions: Vec<String>,
}

// ============================================================================
// 非对称签名 / 验签 / 公钥 / 解密
// ============================================================================

/// 非对称密钥验签请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/52064>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct VerifyByAsymmetricKeyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 签名值
    #[builder(into)]
    pub signature_value: String,
    /// 消息原文或摘要（Base64）
    #[builder(into)]
    pub message: String,
    /// 签名算法，如 `SM2DSA`
    #[builder(into)]
    pub algorithm: String,
    /// `RAW` 或 `DIGEST`，默认 `RAW`
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub message_type: Option<String>,
}

/// 非对称密钥验签返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/52064>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VerifyByAsymmetricKeyResponse {
    /// 签名是否有效
    pub signature_valid: bool,
}

/// 非对称密钥签名请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/52065>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct SignByAsymmetricKeyRequest {
    /// 签名算法，如 `SM2DSA`
    #[builder(into)]
    pub algorithm: String,
    /// 消息原文或摘要（Base64）
    #[builder(into)]
    pub message: String,
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// `RAW` 或 `DIGEST`，默认 `RAW`
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub message_type: Option<String>,
}

/// 非对称密钥签名返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/52065>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct SignByAsymmetricKeyResponse {
    /// 签名（Base64）
    pub signature: String,
}

/// 后量子密码算法验签请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/90739>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PostQuantumCryptoVerifyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 签名值
    #[builder(into)]
    pub signature_value: String,
    /// Base64 消息原文（编码前不超过 4096 字节）
    #[builder(into)]
    pub message: String,
}

/// 后量子密码算法验签返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/90739>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PostQuantumCryptoVerifyResponse {
    /// 签名是否有效
    pub signature_valid: bool,
}

/// 后量子密码算法签名请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/90740>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct PostQuantumCryptoSignRequest {
    /// Base64 消息原文
    #[builder(into)]
    pub message: String,
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
}

/// 后量子密码算法签名返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/90740>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PostQuantumCryptoSignResponse {
    /// 签名值（Base64）
    pub signature: String,
}

/// 获取非对称密钥公钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/42140>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GetPublicKeyRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
}

/// 获取非对称密钥公钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/42140>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct GetPublicKeyResponse {
    /// CMK ID
    pub key_id: String,
    /// Base64 公钥
    pub public_key: String,
    /// PEM 公钥
    pub public_key_pem: String,
}

/// SM2 非对称解密请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/42141>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AsymmetricSm2DecryptRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// C1C3C2_ASN1 密文（Base64），原始长度不超过 256 字节
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext: SecretString,
}

/// SM2 非对称解密返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/42141>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AsymmetricSm2DecryptResponse {
    /// CMK ID
    pub key_id: String,
    /// Base64 明文
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plaintext: SecretString,
}

/// RSA 非对称解密请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/42142>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AsymmetricRsaDecryptRequest {
    /// CMK ID
    #[builder(into)]
    pub key_id: String,
    /// 公钥加密后的密文（Base64）
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub ciphertext: SecretString,
    /// `RSAES_PKCS1_V1_5` / `RSAES_OAEP_SHA_1` / `RSAES_OAEP_SHA_256`
    #[builder(into)]
    pub algorithm: String,
}

/// RSA 非对称解密返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/42142>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AsymmetricRsaDecryptResponse {
    /// CMK ID
    pub key_id: String,
    /// Base64 明文
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plaintext: SecretString,
}

// ============================================================================
// 白盒密钥
// ============================================================================

/// 白盒加密请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43433>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EncryptByWhiteBoxRequest {
    /// 白盒密钥 ID
    #[builder(into)]
    pub key_id: String,
    /// Base64 明文，原始长度不超过 4KB（官方字段 `PlainText`）
    #[builder(into)]
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub plain_text: SecretString,
    /// 16 字节 IV（Base64）；不传则由服务端生成
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub initialization_vector: Option<String>,
}

/// 白盒加密返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43433>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct EncryptByWhiteBoxResponse {
    /// 初始化向量（Base64）
    pub initialization_vector: String,
    /// 密文（Base64，官方字段 `CipherText`）
    #[serde(serialize_with = "tencent_cloud_common::serialize_secret")]
    pub cipher_text: SecretString,
}

/// 批量启用白盒密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43434>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableWhiteBoxKeysRequest {
    /// 白盒密钥 ID 列表，最多 50
    pub key_ids: Vec<String>,
}

/// 启用白盒密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43435>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct EnableWhiteBoxKeyRequest {
    /// 白盒密钥 ID
    #[builder(into)]
    pub key_id: String,
}

/// 批量禁用白盒密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43436>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableWhiteBoxKeysRequest {
    /// 白盒密钥 ID 列表，最多 50
    pub key_ids: Vec<String>,
}

/// 禁用白盒密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43437>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DisableWhiteBoxKeyRequest {
    /// 白盒密钥 ID
    #[builder(into)]
    pub key_id: String,
}

/// 获取白盒密钥服务状态请求（无业务参数）
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43438>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWhiteBoxServiceStatusRequest {}

/// 获取白盒密钥服务状态返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43438>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWhiteBoxServiceStatusResponse {
    /// 白盒密钥服务是否可用
    pub service_enabled: bool,
}

/// 获取白盒密钥列表请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43439>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWhiteBoxKeyDetailsRequest {
    /// `0` disabled，`1` enabled
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_status: Option<i64>,
    /// 偏移量，缺省 `0`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// 缺省 `0` 表示不分页
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    /// 标签过滤条件
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tag_filters: Vec<TagFilter>,
}

/// 获取白盒密钥列表返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43439>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWhiteBoxKeyDetailsResponse {
    /// 白盒密钥信息列表
    pub key_infos: Vec<WhiteboxKeyInfo>,
    /// 总数
    pub total_count: u64,
}

/// 展示白盒密钥信息请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43440>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWhiteBoxKeyRequest {
    /// 白盒密钥 ID
    #[builder(into)]
    pub key_id: String,
}

/// 展示白盒密钥信息返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43440>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWhiteBoxKeyResponse {
    /// 白盒密钥信息
    pub key_info: WhiteboxKeyInfo,
}

/// 获取白盒解密密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43441>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWhiteBoxDecryptKeyRequest {
    /// 白盒密钥 ID
    #[builder(into)]
    pub key_id: String,
}

/// 获取白盒解密密钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43441>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWhiteBoxDecryptKeyResponse {
    /// 白盒解密密钥（Base64）
    pub decrypt_key: String,
}

/// 删除白盒密钥请求（须先禁用）
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43442>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteWhiteBoxKeyRequest {
    /// 白盒密钥 ID
    #[builder(into)]
    pub key_id: String,
}

/// 创建白盒密钥请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43443>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateWhiteBoxKeyRequest {
    /// 别名，1–60 个字母数字 `-` `_`，不可重复
    #[builder(into)]
    pub alias: String,
    /// `AES_256` 或 `SM4`
    #[builder(into)]
    pub algorithm: String,
    /// 描述
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub description: Option<String>,
    /// 标签列表
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tags: Vec<Tag>,
}

/// 创建白盒密钥返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/43443>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateWhiteBoxKeyResponse {
    /// 加密密钥（Base64）
    pub encrypt_key: String,
    /// 解密密钥（Base64）
    pub decrypt_key: String,
    /// 白盒密钥 ID
    pub key_id: String,
    /// 标签操作返回码
    pub tag_code: i64,
    /// 标签操作返回信息
    pub tag_msg: String,
}

/// 覆盖白盒密钥设备指纹请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/45805>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OverwriteWhiteBoxDeviceFingerprintsRequest {
    /// 白盒密钥 ID
    #[builder(into)]
    pub key_id: String,
    /// 指纹列表；传空数组表示删除该密钥全部指纹。最多 200 条。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_fingerprints: Option<Vec<DeviceFingerprint>>,
}

/// 获取白盒密钥设备指纹列表请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/45806>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeWhiteBoxDeviceFingerprintsRequest {
    /// 白盒密钥 ID
    #[builder(into)]
    pub key_id: String,
}

/// 获取白盒密钥设备指纹列表返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/45806>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeWhiteBoxDeviceFingerprintsResponse {
    /// 设备指纹列表
    pub device_fingerprints: Vec<DeviceFingerprint>,
}

/// 创建 KMS 实例请求
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/140190>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, GetClientToken)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CreateKmsInstanceRequest {
    /// 付费类型，如 `PREPAID`
    #[builder(into)]
    pub instance_charge_type: String,
    /// 版本，如 `professional`
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub product_version: Option<String>,
    /// 预付费信息
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_charge_prepaid: Option<InstanceChargePrepaid>,
    /// 可重入客户端 Token
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub client_token: Option<String>,
    /// 标签列表
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tags: Vec<Tag>,
}

/// 创建 KMS 实例返回
///
/// 官方文档：<https://cloud.tencent.com/document/product/573/140190>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CreateKmsInstanceResponse {
    /// 实例 ID
    pub instance_id: String,
    /// 计费订单号
    pub deal_name: String,
    /// 计费冻结流水号
    pub bill_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use secrecy::ExposeSecret;

    #[test]
    fn test_generate_random_request_json() -> Result<()> {
        let req = GenerateRandomRequest::builder().number_of_bytes(16).build();
        let json = serde_json::to_string(&req)?;
        assert_eq!(json, r#"{"NumberOfBytes":16}"#);
        Ok(())
    }

    #[test]
    fn test_generate_random_response_json() -> Result<()> {
        let json = r#"{"Plaintext":"17mvQgMl0sbM7OAJ7fpLsA=="}"#;
        let resp: GenerateRandomResponse = serde_json::from_str(json)?;
        assert_eq!(resp.plaintext.expose_secret(), "17mvQgMl0sbM7OAJ7fpLsA==");
        Ok(())
    }

    #[test]
    fn test_unbind_cloud_resource_request_json() -> Result<()> {
        let req = UnbindCloudResourceRequest::builder()
            .key_id("23e80852-1e38-11e9-b129-5cb9019b4b01")
            .product_id("ssm")
            .resource_id("resourceId")
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"KeyId\""));
        assert!(json.contains("\"ProductId\":\"ssm\""));
        Ok(())
    }

    #[test]
    fn test_list_data_keys_empty_body() -> Result<()> {
        let req = ListDataKeysRequest::default();
        let json = serde_json::to_string(&req)?;
        assert_eq!(json, "{}");
        Ok(())
    }

    #[test]
    fn test_list_key_detail_tag_filters() -> Result<()> {
        let req = ListKeyDetailRequest::builder()
            .offset(0u64)
            .limit(10u64)
            .origin("TENCENT_KMS")
            .tag_filters(vec![
                TagFilter::builder()
                    .tag_key("env")
                    .tag_value(vec!["dev".into()])
                    .build(),
            ])
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"TagFilters\""));
        assert!(json.contains("\"TagKey\":\"env\""));
        Ok(())
    }

    #[test]
    fn test_data_key_metadata_json() -> Result<()> {
        let json = r#"{"DataKeyMetadatas":[{"DataKeyId":"id1","KeyState":"Enabled","NumberOfBytes":32}],"TotalCount":1}"#;
        let resp: ListDataKeyDetailResponse = serde_json::from_str(json)?;
        assert_eq!(resp.total_count, 1);
        assert_eq!(resp.data_key_metadatas[0].data_key_id, "id1");
        Ok(())
    }

    #[test]
    fn test_re_encrypt_response_json() -> Result<()> {
        let json = r#"{"CiphertextBlob":"c","KeyId":"k","SourceKeyId":"s","ReEncrypted":true}"#;
        let resp: ReEncryptResponse = serde_json::from_str(json)?;
        assert!(resp.re_encrypted);
        assert_eq!(resp.key_id, "k");
        Ok(())
    }

    #[test]
    fn test_post_quantum_plain_text_json() -> Result<()> {
        let req = PostQuantumCryptoEncryptRequest::builder()
            .key_id("k1")
            .plain_text("dGVzdAo=")
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"PlainText\":\"dGVzdAo=\""));
        let resp: PostQuantumCryptoDecryptResponse =
            serde_json::from_str(r#"{"KeyId":"k1","PlainText":"dGVzdAo="}"#)?;
        assert_eq!(resp.plain_text.expose_secret(), "dGVzdAo=");
        Ok(())
    }

    #[test]
    fn test_get_service_status_hsm_json() -> Result<()> {
        let json = r#"{"ServiceEnabled":true,"ExclusiveHSMEnabled":true,"ExclusiveVSMEnabled":false,"ExclusiveHSMList":[{"HsmClusterId":"cls-hsm-1","HsmClusterName":"n","CmkUserCount":8,"CmkLimit":1000}]}"#;
        let resp: GetServiceStatusResponse = serde_json::from_str(json)?;
        assert!(resp.service_enabled);
        assert!(resp.exclusive_hsm_enabled);
        assert_eq!(resp.exclusive_hsm_list[0].hsm_cluster_id, "cls-hsm-1");
        Ok(())
    }

    #[test]
    fn test_create_key_request_json() -> Result<()> {
        let req = CreateKeyRequest::builder()
            .alias("test8-lzc")
            .key_usage("ENCRYPT_DECRYPT")
            .r#type(1)
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"Alias\":\"test8-lzc\""));
        assert!(json.contains("\"Type\":1"));
        Ok(())
    }

    #[test]
    fn test_list_algorithms_empty_body() -> Result<()> {
        let json = serde_json::to_string(&ListAlgorithmsRequest::default())?;
        assert_eq!(json, "{}");
        Ok(())
    }

    #[test]
    fn test_encrypt_by_white_box_json() -> Result<()> {
        let req = EncryptByWhiteBoxRequest::builder()
            .key_id("k1")
            .plain_text("dGVzdAo=")
            .initialization_vector("iv==")
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"PlainText\""));
        let resp: EncryptByWhiteBoxResponse =
            serde_json::from_str(r#"{"CipherText":"c==","InitializationVector":"iv=="}"#)?;
        assert_eq!(resp.cipher_text.expose_secret(), "c==");
        Ok(())
    }

    #[test]
    fn test_overwrite_fingerprints_empty_array() -> Result<()> {
        let req = OverwriteWhiteBoxDeviceFingerprintsRequest::builder()
            .key_id("k1")
            .device_fingerprints(vec![])
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"DeviceFingerprints\":[]"));
        Ok(())
    }

    #[test]
    fn test_verify_by_asymmetric_key_json() -> Result<()> {
        let resp: VerifyByAsymmetricKeyResponse =
            serde_json::from_str(r#"{"SignatureValid":true}"#)?;
        assert!(resp.signature_valid);
        Ok(())
    }

    #[test]
    fn test_create_kms_instance_request_json() -> Result<()> {
        let req = CreateKmsInstanceRequest::builder()
            .instance_charge_type("PREPAID")
            .product_version("professional")
            .instance_charge_prepaid(
                InstanceChargePrepaid::builder()
                    .period(1)
                    .renew_flag(1)
                    .build(),
            )
            .client_token("tok")
            .build();
        let json = serde_json::to_string(&req)?;
        assert!(json.contains("\"InstanceChargeType\":\"PREPAID\""));
        assert!(json.contains("\"Period\":1"));
        assert!(json.contains("\"RenewFlag\":1"));
        Ok(())
    }
}
