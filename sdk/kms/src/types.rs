//! KMS 共用数据结构
//!
//! 官方文档：<https://cloud.tencent.com/document/api/573/34431>

use bon::Builder;
use serde::{Deserialize, Serialize};

/// 共享成员账号信息
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct MemberAccount {
    /// 成员账号 AppId。示例值：`260082377`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_app_id: Option<i64>,
    /// 成员账号 UIN。示例值：`700002334915881`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_uin: Option<i64>,
}

/// 标签
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct Tag {
    /// 标签键。示例值：`"env"`
    #[builder(into)]
    pub tag_key: String,
    /// 标签值。示例值：`"dev"`
    #[builder(into)]
    pub tag_value: String,
}

/// 标签过滤条件
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct TagFilter {
    /// 标签键。示例值：`"env"`
    #[builder(into)]
    pub tag_key: String,
    /// 标签值列表
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[builder(default)]
    pub tag_value: Vec<String>,
}

/// ListKeys 返回的 CMK 标识
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct Key {
    /// CMK 全局唯一标识
    pub key_id: String,
}

/// ListDataKeys 返回的数据密钥标识
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DataKey {
    /// DataKey 全局唯一标识
    pub data_key_id: String,
}

/// 数据密钥属性信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DataKeyMetadata {
    /// DataKey 全局唯一标识
    pub data_key_id: String,
    /// 关联 CMK ID
    pub key_id: String,
    /// CMK 名称
    pub key_name: String,
    /// 数据密钥名称
    pub data_key_name: String,
    /// 数据密钥长度（字节）
    pub number_of_bytes: i64,
    /// 创建时间（Unix 时间戳）
    pub create_time: i64,
    /// 描述
    pub description: String,
    /// 状态：`Enabled` / `Disabled` / `PendingDelete`
    pub key_state: String,
    /// 创建者 UIN
    pub creator_uin: i64,
    /// 创建者：`user` 或云产品名
    pub owner: String,
    /// 计划删除时间；`0` 表示未计划删除
    pub deletion_date: i64,
    /// 密钥材料来源：`TENCENT_KMS` / `EXTERNAL`
    pub origin: String,
    /// HSM 集群 ID
    pub hsm_cluster_id: String,
    /// 资源 ID
    pub resource_id: String,
    /// 是否同步副本：`0` 主本，`1` 副本
    pub is_sync_replica: i64,
    /// 同步源地域
    pub source_region: String,
    /// 同步状态：`0` 未同步 / `1` 成功 / `2` 失败 / `3` 同步中
    pub sync_status: i64,
    /// 同步结果描述
    pub sync_messages: String,
    /// 同步开始时间
    pub sync_start_time: i64,
    /// 同步结束时间
    pub sync_end_time: i64,
    /// 同步源 HSM 集群
    pub source_hsm_cluster_id: String,
    /// 成员账号 AppId
    pub account_app_id: i64,
    /// 成员账号 UIN
    pub account_uin: i64,
    /// 成员账号名称
    pub account_name: String,
    /// 创建者 UIN（字符串）
    pub creator_uin_string: String,
}

/// CMK 属性信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct KeyMetadata {
    /// CMK 全局唯一标识
    pub key_id: String,
    /// 别名
    pub alias: String,
    /// 创建时间（Unix 时间戳）
    pub create_time: i64,
    /// 描述
    pub description: String,
    /// 状态：`Enabled` / `Disabled` / `PendingDelete` / `PendingImport` / `Archived`
    pub key_state: String,
    /// 用途，如 `ENCRYPT_DECRYPT`
    pub key_usage: String,
    /// CMK 类型：`2` FIPS 140-2，`4` 国密
    pub r#type: i64,
    /// 创建者 UIN
    pub creator_uin: i64,
    /// 是否开启密钥轮换
    pub key_rotation_enabled: bool,
    /// 创建者：`user` 或云产品名
    pub owner: String,
    /// 下次轮换时间
    pub next_rotate_time: i64,
    /// 计划删除时间
    pub deletion_date: i64,
    /// 密钥材料来源：`TENCENT_KMS` / `EXTERNAL`
    pub origin: String,
    /// EXTERNAL 材料有效期；`0` 表示不过期
    pub valid_to: i64,
    /// 资源 ID
    pub resource_id: String,
    /// HSM 集群 ID
    pub hsm_cluster_id: String,
    /// 轮转周期（天）
    pub rotate_days: i64,
    /// 上次轮转时间
    pub last_rotate_time: i64,
    /// 是否同步副本：`0` 主本，`1` 副本
    pub is_sync_replica: i64,
    /// 同步源地域
    pub source_region: String,
    /// 同步状态
    pub sync_status: i64,
    /// 同步结果描述
    pub sync_messages: String,
    /// 同步开始时间
    pub sync_start_time: i64,
    /// 同步结束时间
    pub sync_end_time: i64,
    /// 同步源 HSM 集群
    pub source_hsm_cluster_id: String,
    /// 成员账号 AppId
    pub account_app_id: i64,
    /// 成员账号 UIN
    pub account_uin: i64,
    /// 成员账号名称
    pub account_name: String,
    /// 创建者 UIN（字符串）
    pub creator_uin_string: String,
}

/// ListAlgorithms 返回的算法标识
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct AlgorithmInfo {
    /// 算法用途标识，如 `ENCRYPT_DECRYPT` / `ASYMMETRIC_DECRYPT_SM2`
    pub key_usage: String,
    /// 算法名称，如 `SM4` / `SM2` / `RSA_2048`
    pub algorithm: String,
}

/// 独享版 HSM 集群
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct ExclusiveHsm {
    /// 独享集群 ID
    pub hsm_cluster_id: String,
    /// 独享集群名称
    pub hsm_cluster_name: String,
    /// 根密钥使用量
    pub cmk_user_count: i64,
    /// 根密钥额度
    pub cmk_limit: i64,
}

/// 同步任务目标地域
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DestinationSyncConfig {
    /// 目标地域，如 `ap-guangzhou`
    pub destination_region: String,
    /// HSM 集群 ID；空表示公有云共享集群
    pub hsm_cluster_id: String,
}

/// 地域 QPS 扩展包
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct RegionQps {
    /// 地域
    pub region: String,
    /// QPS
    pub qps: i64,
}

/// 预付费计费信息
///
/// 官方文档：<https://cloud.tencent.com/document/api/573/34431>
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct InstanceChargePrepaid {
    /// 按月购买时长，区间 `[1, 100]`
    pub period: i64,
    /// 续费标记：`0` 未设置，`1` 自动续费，`2` 不自动续费
    pub renew_flag: i64,
}

/// 白盒密钥设备指纹
#[derive(Debug, Clone, Default, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeviceFingerprint {
    /// 指纹信息
    #[builder(into)]
    pub identity: String,
    /// 描述，如 IP、设备名
    #[serde(skip_serializing_if = "skip_empty_str")]
    #[builder(into)]
    pub description: Option<String>,
}

fn skip_empty_str(v: &Option<String>) -> bool {
    v.as_ref().is_none_or(|s| s.is_empty())
}

/// 白盒密钥信息
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct WhiteboxKeyInfo {
    /// 白盒密钥 ID
    pub key_id: String,
    /// 别名
    pub alias: String,
    /// 创建者 UIN
    pub creator_uin: i64,
    /// 描述
    pub description: String,
    /// 创建时间（Unix 时间戳）
    pub create_time: i64,
    /// 状态：`Enabled` / `Disabled`
    pub status: String,
    /// 属主 UIN
    pub owner_uin: i64,
    /// 算法，如 `SM4` / `AES_256`
    pub algorithm: String,
    /// 白盒加密密钥（Base64）
    pub encrypt_key: String,
    /// 白盒解密密钥（Base64）
    pub decrypt_key: String,
    /// 资源 ID
    pub resource_id: String,
    /// 是否绑定设备指纹
    pub device_fingerprint_bind: bool,
}
