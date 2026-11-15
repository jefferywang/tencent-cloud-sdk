use bon::Builder;

use super::tagging::NewObjectTagging;

/// 批量复制参数
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosPutObjectCopy {
    /// ACL 复制方式：`Copy` / `Replaced` / `Add`
    ///
    /// * `Copy`：继承源对象ACL。
    /// * `Replaced`：替换源 ACL。
    /// * `Add`：在源 ACL 的基础上添加新的 ACL。
    #[builder(into)]
    #[serde(
        rename = "AccessControlDirective",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub access_control_directive: Option<String>,

    /// 控制对象的具体访问权限
    #[serde(
        rename = "AccessControlGrants",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub access_control_grants: Option<AccessControlGrants>,

    /// 定义对象的 ACL 属性。有效值：`private` / `public-read`
    #[builder(into)]
    #[serde(
        rename = "CannedAccessControlList",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub canned_access_control_list: Option<String>,

    /// 是否替换源对象前缀
    #[serde(
        rename = "PrefixReplace",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prefix_replace: Option<bool>,

    /// 待替换的源前缀
    #[builder(into)]
    #[serde(
        rename = "ResourcesPrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub resources_prefix: Option<String>,

    /// 替换后的目标前缀
    #[builder(into)]
    #[serde(
        rename = "TargetKeyPrefix",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub target_key_prefix: Option<String>,

    /// 对象在该时间后被修改才执行
    #[builder(into)]
    #[serde(
        rename = "ModifiedSinceConstraint",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub modified_since_constraint: Option<String>,

    /// 对象在该时间后未被修改才执行
    #[builder(into)]
    #[serde(
        rename = "UnModifiedSinceConstraint",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub unmodified_since_constraint: Option<String>,

    /// 元数据复制方式：`Copy` / `Replaced` / `Add`
    ///
    /// * `Copy`：继承源对象元数据。
    /// * `Replaced`：替换源元数据。
    /// * `Add`：在源元数据的基础上添加新的元数据。
    #[builder(into)]
    #[serde(
        rename = "MetadataDirective",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_directive: Option<String>,

    /// 新元数据
    #[serde(
        rename = "NewObjectMetadata",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub new_object_metadata: Option<NewObjectMetadata>,

    /// 标签复制方式：`Copy` / `Replaced` / `Add`
    ///
    /// * `Copy`：继承源对象标签。
    /// * `Replaced`：替换源标签。
    /// * `Add`：在源标签的基础上添加新的标签。
    #[builder(into)]
    #[serde(
        rename = "TaggingDirective",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tagging_directive: Option<String>,

    /// 新标签
    #[serde(
        rename = "NewObjectTagging",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub new_object_tagging: Option<NewObjectTagging>,

    /// 存储类型，如 `STANDARD`、`STANDARD_IA`。默认值为 `STANDARD`。
    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 存储类型
    pub storage_class: Option<String>,

    /// 目标存储桶 ARN（必填），如
    /// `qcs::cos:ap-chengdu:uid/1250000000:examplebucket-1250000000`
    #[builder(into)]
    #[serde(rename = "TargetResource")]
    pub target_resource: String,
}

/// ACL 授权列表
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccessControlGrants {
    /// 授权列表
    #[serde(rename = "COSGrant", default)]
    pub grants: Vec<CosGrant>,
}

/// 单项 ACL 授权
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct CosGrant {
    /// 被授权者
    #[serde(rename = "Grantee")]
    pub grantee: BatchGrantee,

    /// `READ` / `WRITE` / `FULL_CONTROL`
    #[builder(into)]
    #[serde(rename = "Permission")]
    pub permission: String,
}

/// 批量处理被授权者
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct BatchGrantee {
    #[builder(into)]
    #[serde(
        rename = "DisplayName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 显示名称
    pub display_name: Option<String>,

    /// qcs 用户 ID，如 `qcs::cam::uin/100000000001:uin/100000000001`
    #[builder(into)]
    #[serde(rename = "Identifier")]
    pub identifier: String,

    /// 目前仅支持 `ID`
    #[builder(into)]
    #[serde(rename = "TypeIdentifier")]
    pub type_identifier: String,
}

/// 新对象元数据
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct NewObjectMetadata {
    #[builder(into)]
    #[serde(
        rename = "CacheControl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// Cache-Control
    pub cache_control: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "ContentDisposition",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// Content-Disposition
    pub content_disposition: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "ContentEncoding",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// Content-Encoding
    pub content_encoding: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "ContentType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 是否按 Content-Type 过滤
    pub content_type: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "HttpExpiresDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// Expires 时间
    pub http_expires_date: Option<String>,

    /// 服务端加密算法，目前仅支持 `AES256`
    #[builder(into)]
    #[serde(
        rename = "SSEAlgorithm",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sse_algorithm: Option<String>,

    /// 用户自定义元数据
    #[serde(
        rename = "UserMetadata",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_metadata: Option<UserMetadataList>,
}

/// 用户自定义元数据列表
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserMetadataList {
    /// 字段成员列表
    #[serde(rename = "member", default)]
    pub member: Vec<MetadataEntry>,
}

/// 元数据键值对
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct MetadataEntry {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}
