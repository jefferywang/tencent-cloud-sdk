use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::{
    AclHeaderOptions, CosOptions, FromHttpResponse, FromResponseHeaders, Region,
    object::AccessControlPolicy, service::Owner,
};

/// HEAD Bucket 的返回结果（来自响应头）
#[derive(Debug, Clone, Default, PartialEq, FromResponseHeaders, FromHttpResponse)]
#[cos(from_http = "headers")]
pub struct BucketHeadResult {
    /// 存储桶所在地域，如 `ap-beijing`
    #[cos(header = "x-cos-bucket-region")]
    pub region: Option<Region>,

    /// 存储桶 AZ 类型，仅多 AZ 存储桶返回，值固定为 `MAZ`
    #[cos(header = "x-cos-bucket-az-type")]
    pub az_type: Option<String>,
}

/// 创建存储桶的选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketPutOptions {
    /// ACL 权限设置（展开为 `x-cos-acl`、`x-cos-grant-*` 请求头）
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 多 AZ 配置（XML 请求体）
    #[cos(body = "xml")]
    pub bucket_config: Option<CreateBucketConfiguration>,

    /// 创建时打标签（x-cos-tagging 头部，格式 "key1=value1&key2=value2"）
    #[builder(into)]
    #[cos(header = "x-cos-tagging")]
    pub x_cos_tagging: Option<String>,
}

#[derive(Debug, Clone, Builder, Serialize)]
pub struct CreateBucketConfiguration {
    /// 多 AZ 配置
    #[builder(into)]
    #[serde(rename = "BucketAZConfig", skip_serializing_if = "Option::is_none")]
    pub bucket_az_config: Option<String>,
}

/// PUT Bucket ACL 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7737>
///
/// 通过请求头或 XML 请求体设置 ACL，**二者只能选其一**。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct BucketPutAclOptions {
    /// 通过 `x-cos-acl` / `x-cos-grant-*` 请求头设置 ACL
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 通过 XML 请求体设置完整 ACL 策略
    #[cos(body = "xml")]
    pub access_control_policy: Option<AccessControlPolicy>,
}

/// 存储桶 CORS 配置（PUT / GET Bucket cors 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/8279>
/// - GET：<https://cloud.tencent.com/document/product/436/8274>
///
/// 最多 100 条 [`CorsRule`]；配置 XML 不超过 64KB。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "CORSConfiguration")]
pub struct CorsConfiguration {
    /// CORS 规则列表
    #[serde(rename = "CORSRule", default)]
    pub rules: Vec<CorsRule>,

    /// 是否返回 `Vary: Origin` 头部，默认 `false`
    #[serde(
        rename = "ResponseVary",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub response_vary: Option<bool>,
}

/// 单条 CORS 规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct CorsRule {
    /// 规则 ID（可选，便于 GET 时定位）
    #[builder(into)]
    #[serde(rename = "ID", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 允许的来源，可配置多个；支持 `*`（不推荐）
    #[serde(rename = "AllowedOrigin", default)]
    pub allowed_origins: Vec<String>,

    /// 允许的方法：`PUT` / `GET` / `POST` / `DELETE` / `HEAD`
    #[serde(rename = "AllowedMethod", default)]
    pub allowed_methods: Vec<String>,

    /// 允许的自定义请求头，可配置 `*`
    #[serde(
        rename = "AllowedHeader",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub allowed_headers: Vec<String>,

    /// 暴露给浏览器的响应头（不可为 `*`）
    #[serde(
        rename = "ExposeHeader",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub expose_headers: Vec<String>,

    /// 预检结果缓存秒数
    #[serde(
        rename = "MaxAgeSeconds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_age_seconds: Option<i64>,
}

/// 生命周期配置（PUT / GET Bucket lifecycle 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/8280>
/// - GET：<https://cloud.tencent.com/document/product/436/8278>
///
/// 每个存储桶最多 1000 条规则；PUT 为覆盖写。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "LifecycleConfiguration")]
pub struct LifecycleConfiguration {
    /// 生命周期规则列表
    #[serde(rename = "Rule", default)]
    pub rules: Vec<LifecycleRule>,
}

/// 单条生命周期规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleRule {
    /// 规则 ID（≤255 字符）
    #[builder(into)]
    #[serde(rename = "ID", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 对象筛选条件
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<LifecycleFilter>,

    /// 是否启用：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status")]
    pub status: String,

    /// 过期删除（当前版本）
    #[serde(
        rename = "Expiration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub expiration: Option<LifecycleExpiration>,

    /// 存储类型转换（可多条）
    #[builder(default)]
    #[serde(rename = "Transition", default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<LifecycleTransition>,

    /// 清理未完成分块上传
    #[serde(
        rename = "AbortIncompleteMultipartUpload",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub abort_incomplete_multipart_upload: Option<AbortIncompleteMultipartUpload>,

    /// 非当前版本过期
    #[serde(
        rename = "NoncurrentVersionExpiration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub noncurrent_version_expiration: Option<NoncurrentVersionExpiration>,

    /// 非当前版本转换（可多条）
    #[builder(default)]
    #[serde(
        rename = "NoncurrentVersionTransition",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub noncurrent_version_transitions: Vec<NoncurrentVersionTransition>,
}

/// 生命周期对象筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleFilter {
    /// 仅匹配此前缀（与 [`and`](Self::and) / 单标签互斥场景见文档）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 单标签筛选
    #[serde(rename = "Tag", default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<LifecycleTag>,

    /// 组合筛选（前缀 + 多标签 / 对象大小等）
    #[serde(rename = "And", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<LifecycleAndOperator>,
}

/// 组合筛选条件
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleAndOperator {
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "PrefixNotEquals",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prefix_not_equals: Option<String>,

    /// 对象大小必须大于该值（字节），且 ≥ 65536
    #[serde(
        rename = "ObjectSizeGreaterThan",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub object_size_greater_than: Option<i64>,

    /// 对象大小必须小于该值（字节），且 ≥ 65537
    #[serde(
        rename = "ObjectSizeLessThan",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub object_size_less_than: Option<i64>,

    /// 标签（最多 10 个）
    #[builder(default)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<LifecycleTag>,
}

/// 生命周期标签筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleTag {
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

/// 当前版本过期配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleExpiration {
    /// 指定日期（与 Days 互斥）
    #[builder(into)]
    #[serde(rename = "Date", default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,

    /// 最后修改后多少天过期（正整数，≤3650）
    #[serde(rename = "Days", default, skip_serializing_if = "Option::is_none")]
    pub days: Option<i32>,

    /// 是否删除无历史版本的删除标记
    #[serde(
        rename = "ExpiredObjectDeleteMarker",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub expired_object_delete_marker: Option<bool>,
}

/// 当前版本存储类型转换
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleTransition {
    #[builder(into)]
    #[serde(rename = "Date", default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,

    /// 最后修改后多少天转换（非负整数，≤3650）
    #[serde(rename = "Days", default, skip_serializing_if = "Option::is_none")]
    pub days: Option<i32>,

    /// 目标存储类型，如 `STANDARD_IA`、`ARCHIVE`
    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub storage_class: Option<String>,

    /// 基于访问时间的规则（与 Days 互斥）
    #[serde(
        rename = "AccessFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub access_frequency: Option<AccessFrequency>,
}

/// 基于访问时间（Atime）的沉降条件
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct AccessFrequency {
    /// 连续访问天数（≤365）
    #[serde(rename = "RecentDays")]
    pub recent_days: i32,

    /// 该天数内访问次数低于此值则沉降
    #[serde(rename = "AccessCountLessThan")]
    pub access_count_less_than: i32,
}

/// 清理未完成分块上传
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct AbortIncompleteMultipartUpload {
    /// 分块上传开始后多少天内必须完成
    #[serde(rename = "DaysAfterInitiation")]
    pub days_after_initiation: i32,
}

/// 非当前版本过期
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct NoncurrentVersionExpiration {
    #[serde(
        rename = "NoncurrentDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub noncurrent_days: Option<i32>,
}

/// 非当前版本存储类型转换
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct NoncurrentVersionTransition {
    #[serde(
        rename = "NoncurrentDays",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub noncurrent_days: Option<i32>,

    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub storage_class: Option<String>,

    #[serde(
        rename = "AccessFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub access_frequency: Option<AccessFrequency>,
}

/// 存储桶权限策略（PUT / GET Bucket policy 的 JSON 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/8282>
/// - GET：<https://cloud.tencent.com/document/product/436/8276>
///
/// 字段名同时兼容文档 PascalCase 与部分实现的 lowercase。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "json")]
pub struct BucketPolicy {
    /// 策略语法版本，一般为 `"2.0"`
    #[builder(into)]
    #[serde(rename = "version", alias = "Version", default)]
    pub version: String,

    /// 权限声明列表
    #[builder(default)]
    #[serde(rename = "Statement", alias = "statement", default)]
    pub statement: Vec<BucketPolicyStatement>,
}

/// 单条存储桶策略声明
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct BucketPolicyStatement {
    /// 策略 ID
    #[builder(into)]
    #[serde(
        rename = "Sid",
        alias = "sid",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sid: Option<String>,

    /// 委托人
    #[serde(
        rename = "Principal",
        alias = "principal",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub principal: Option<BucketPolicyPrincipal>,

    /// `allow` / `deny`
    #[builder(into)]
    #[serde(rename = "Effect", alias = "effect")]
    pub effect: String,

    /// 操作列表，如 `name/cos:GetBucket`
    #[builder(default)]
    #[serde(rename = "Action", alias = "action", default)]
    pub action: Vec<String>,

    /// 资源列表（六段式 QCS）
    #[builder(default)]
    #[serde(rename = "Resource", alias = "resource", default)]
    pub resource: Vec<String>,

    /// 生效条件
    #[serde(
        rename = "Condition",
        alias = "condition",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub condition: Option<serde_json::Value>,
}

/// 策略委托人
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct BucketPolicyPrincipal {
    /// qcs 身份列表
    #[builder(default)]
    #[serde(rename = "qcs", default)]
    pub qcs: Vec<String>,
}

/// 列出对象的请求选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketGetObjectsOptions {
    /// 前缀过滤
    #[cos(query = "prefix")]
    pub prefix: Option<String>,

    /// 分隔符
    #[cos(query = "delimiter")]
    pub delimiter: Option<String>,

    /// 编码类型
    #[cos(query = "encoding-type")]
    pub encoding_type: Option<String>,

    /// 起始标记（分页）
    #[cos(query = "marker")]
    pub marker: Option<String>,

    /// 单次返回最大数量
    #[cos(query = "max-keys")]
    pub max_keys: Option<u32>,
}

/// 公共前缀（列对象时按 delimiter 分组的结果）
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CommonPrefix {
    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,
}

/// 对象信息（列表中的对象）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ObjectInfo {
    /// 对象键名
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 最后修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// ETag
    #[serde(rename = "ETag", default)]
    pub etag: String,

    /// 对象大小（字节）
    #[serde(rename = "Size", default)]
    pub size: u64,

    /// 所有者
    #[serde(rename = "Owner", default)]
    pub owner: Option<Owner>,

    /// 存储类型
    #[serde(rename = "StorageClass", default)]
    pub storage_class: String,

    /// 存储层级（如智能分层中的层级）
    #[serde(
        rename = "StorageTier",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub storage_tier: Option<String>,

    /// 恢复状态（归档对象恢复时）
    #[serde(
        rename = "RestoreStatus",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub restore_status: Option<String>,

    /// 版本 ID
    #[serde(rename = "VersionId", default, skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,

    /// 分块号（用于分块列表）
    #[serde(
        rename = "PartNumber",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub part_number: Option<u32>,
}

/// 列出对象的返回结果
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListBucketResult")]
pub struct ListBucketResult {
    /// 存储桶名称
    #[serde(rename = "Name", default)]
    pub name: String,

    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,

    /// 分页标记
    #[serde(rename = "Marker", default)]
    pub marker: String,

    /// 下一页标记
    #[serde(rename = "NextMarker", default)]
    pub next_marker: String,

    /// 最大返回数量
    #[serde(rename = "MaxKeys", default)]
    pub max_keys: u32,

    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 对象列表
    #[serde(rename = "Contents", default)]
    pub contents: Vec<ObjectInfo>,

    /// 公共前缀列表
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,

    /// 分隔符
    #[serde(rename = "Delimiter", default)]
    pub delimiter: String,

    /// 编码类型
    #[serde(rename = "EncodingType", default)]
    pub encoding_type: String,
}

/// 获取对象版本列表的请求选项
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct BucketGetObjectVersionsOptions {
    /// 前缀过滤
    #[builder(into)]
    #[cos(query = "prefix")]
    pub prefix: Option<String>,

    /// 分隔符
    #[builder(into)]
    #[cos(query = "delimiter")]
    pub delimiter: Option<String>,

    /// 编码类型
    #[builder(into)]
    #[cos(query = "encoding-type")]
    pub encoding_type: Option<String>,

    /// 键标记
    #[builder(into)]
    #[cos(query = "key-marker")]
    pub key_marker: Option<String>,

    /// 版本 ID 标记
    #[builder(into)]
    #[cos(query = "version-id-marker")]
    pub version_id_marker: Option<String>,

    /// 单次返回最大数量
    #[builder(into)]
    #[cos(query = "max-keys")]
    pub max_keys: Option<u32>,
}

/// 获取对象版本列表的返回结果
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListVersionsResult")]
pub struct BucketGetObjectVersionsResult {
    /// 编码格式，对应请求中的 encoding-type 参数，且仅当请求中指定了 encoding-type 参数才会返回该节点
    #[serde(rename = "EncodingType", default)]
    pub encoding_type: Option<String>,

    /// 存储桶名称
    #[serde(rename = "Name", default)]
    pub name: String,

    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,

    /// 键标记
    #[serde(rename = "KeyMarker", default)]
    pub key_marker: String,

    /// 版本 ID 标记
    #[serde(rename = "VersionIdMarker", default)]
    pub version_id_marker: String,

    /// 最大返回数量
    #[serde(rename = "MaxKeys", default)]
    pub max_keys: u32,

    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 下一个键标记
    #[serde(rename = "NextKeyMarker", default)]
    pub next_key_marker: String,

    /// 下一个版本 ID 标记
    #[serde(rename = "NextVersionIdMarker", default)]
    pub next_version_id_marker: String,

    /// 分隔符，对应请求中的 delimiter 参数，且仅当请求中指定了 delimiter 参数才会返回该节点
    #[serde(rename = "Delimiter", default)]
    pub delimiter: Option<String>,

    /// 公共前缀列表
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,

    /// 对象版本列表
    #[serde(rename = "Version", default)]
    pub versions: Vec<ObjectVersion>,

    /// 删除标记列表
    #[serde(rename = "DeleteMarker", default)]
    pub delete_markers: Vec<DeleteMarker>,
}

/// 对象版本信息
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ObjectVersion {
    /// 对象键名
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 版本 ID
    #[serde(rename = "VersionId", default)]
    pub version_id: String,

    /// 是否为最新版本
    #[serde(rename = "IsLatest", default)]
    pub is_latest: bool,

    /// 最后修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// ETag
    #[serde(rename = "ETag", default)]
    pub etag: String,

    /// 大小
    #[serde(rename = "Size", default)]
    pub size: u64,

    /// 存储类型
    #[serde(rename = "StorageClass", default)]
    pub storage_class: String,

    /// 当对象为智能分层存储类型时，指示对象当前所处的存储层，枚举值：FREQUENT（高频访问层），INFREQUENT（低频访问层）。仅当 StorageClass 为 INTELLIGENT_TIERING（智能分层存储）时才会返回该节点
    #[serde(rename = "StorageTier", default)]
    pub storage_tier: Option<String>,

    /// 所有者
    #[serde(rename = "Owner", default)]
    pub owner: Option<Owner>,
}

/// 删除标记
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DeleteMarker {
    /// 对象键名
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 版本 ID
    #[serde(rename = "VersionId", default)]
    pub version_id: String,

    /// 是否为最新版本
    #[serde(rename = "IsLatest", default)]
    pub is_latest: bool,

    /// 最后修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// 所有者
    #[serde(rename = "Owner", default)]
    pub owner: Option<Owner>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;
    use http::header::CONTENT_TYPE;

    use crate::{AclHeaderOptions, RequestParts};

    #[test]
    fn test_create_bucket_config_to_body() -> Result<()> {
        let config = CreateBucketConfiguration::builder()
            .bucket_az_config("MAZ")
            .build();
        let xml = quick_xml::se::to_string(&config)?;
        assert_eq!(
            xml,
            "<CreateBucketConfiguration><BucketAZConfig>MAZ</BucketAZConfig></CreateBucketConfiguration>"
        );
        Ok(())
    }

    #[test]
    fn test_put_options_to_headers_and_body() -> Result<()> {
        let opt = BucketPutOptions::builder()
            .acl(
                AclHeaderOptions::builder()
                    .x_cos_acl("private")
                    .x_cos_grant_read("id=\"100000000001\"")
                    .build(),
            )
            .bucket_config(
                CreateBucketConfiguration::builder()
                    .bucket_az_config("MAZ")
                    .build(),
            )
            .x_cos_tagging("k1=v1&k2=v2")
            .build();

        let RequestParts {
            headers,
            query,
            body,
            ..
        } = RequestParts::from_options(Some(&opt))?;
        assert!(query.is_empty());
        assert_eq!(headers.len(), 4);
        assert_eq!(headers["x-cos-acl"], "private");
        assert_eq!(headers["x-cos-grant-read"], "id=\"100000000001\"");
        assert_eq!(headers["x-cos-tagging"], "k1=v1&k2=v2");
        assert_eq!(headers[CONTENT_TYPE], "application/xml");
        assert_eq!(
            body.as_deref(),
            Some(b"<CreateBucketConfiguration><BucketAZConfig>MAZ</BucketAZConfig></CreateBucketConfiguration>".as_slice())
        );
        Ok(())
    }

    /// 对照官方文档的多 AZ 存储桶响应示例
    #[test]
    fn test_bucket_head_result() -> Result<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-bucket-az-type", "MAZ".parse()?);
        headers.insert("x-cos-bucket-region", "ap-beijing".parse()?);
        let result = BucketHeadResult::from_headers(&headers)?;
        assert_eq!(result.region, Some(Region::Beijing));
        assert_eq!(result.az_type.as_deref(), Some("MAZ"));

        // 单 AZ 存储桶不返回 x-cos-bucket-az-type
        let result = BucketHeadResult::from_headers(&http::HeaderMap::new())?;
        assert_eq!(result, BucketHeadResult::default());
        Ok(())
    }

    /// 未设置任何字段时，不产生请求头与请求体
    #[test]
    fn test_put_options_empty() -> Result<()> {
        let opt = BucketPutOptions::builder().build();
        let RequestParts {
            headers,
            query,
            body,
            ..
        } = RequestParts::from_options(Some(&opt))?;
        assert!(headers.is_empty());
        assert!(query.is_empty());
        assert!(body.is_none());
        Ok(())
    }

    #[test]
    fn test_put_acl_options_headers() -> Result<()> {
        let opt = BucketPutAclOptions::builder()
            .acl(
                AclHeaderOptions::builder()
                    .x_cos_acl("public-read")
                    .x_cos_grant_write(r#"id="100000000002""#)
                    .build(),
            )
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-acl"], "public-read");
        assert_eq!(parts.headers["x-cos-grant-write"], r#"id="100000000002""#);
        assert!(parts.body.is_none());
        Ok(())
    }

    #[test]
    fn test_cors_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<CORSConfiguration>",
            "<CORSRule>",
            "<ID>rule1</ID>",
            "<AllowedOrigin>*</AllowedOrigin>",
            "<AllowedMethod>GET</AllowedMethod>",
            "<AllowedMethod>PUT</AllowedMethod>",
            "<AllowedHeader>*</AllowedHeader>",
            "<ExposeHeader>ETag</ExposeHeader>",
            "<ExposeHeader>x-cos-meta-author</ExposeHeader>",
            "<MaxAgeSeconds>600</MaxAgeSeconds>",
            "</CORSRule>",
            "<CORSRule>",
            "<AllowedOrigin>https://example.com</AllowedOrigin>",
            "<AllowedMethod>GET</AllowedMethod>",
            "<ExposeHeader>ETag</ExposeHeader>",
            "<MaxAgeSeconds>600</MaxAgeSeconds>",
            "</CORSRule>",
            "<ResponseVary>true</ResponseVary>",
            "</CORSConfiguration>",
        );
        let cfg: CorsConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.rules.len(), 2);
        assert_eq!(cfg.response_vary, Some(true));
        assert_eq!(cfg.rules[0].id.as_deref(), Some("rule1"));
        assert_eq!(cfg.rules[0].allowed_origins, vec!["*"]);
        assert_eq!(cfg.rules[0].allowed_methods, vec!["GET", "PUT"]);
        assert_eq!(cfg.rules[0].allowed_headers, vec!["*"]);
        assert_eq!(
            cfg.rules[0].expose_headers,
            vec!["ETag", "x-cos-meta-author"]
        );
        assert_eq!(cfg.rules[0].max_age_seconds, Some(600));
        assert_eq!(cfg.rules[1].allowed_origins, vec!["https://example.com"]);

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: CorsConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.rules.len(), 2);
        assert_eq!(again.response_vary, Some(true));
        Ok(())
    }

    #[test]
    fn test_lifecycle_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<LifecycleConfiguration>",
            "<Rule>",
            "<ID>id1</ID>",
            "<Filter><Prefix>documents/</Prefix></Filter>",
            "<Status>Enabled</Status>",
            "<Transition>",
            "<Days>100</Days>",
            "<StorageClass>ARCHIVE</StorageClass>",
            "</Transition>",
            "</Rule>",
            "<Rule>",
            "<ID>id2</ID>",
            "<Filter><Prefix>logs/</Prefix></Filter>",
            "<Status>Enabled</Status>",
            "<Expiration><Days>10</Days></Expiration>",
            "<AbortIncompleteMultipartUpload>",
            "<DaysAfterInitiation>7</DaysAfterInitiation>",
            "</AbortIncompleteMultipartUpload>",
            "</Rule>",
            "</LifecycleConfiguration>",
        );
        let cfg: LifecycleConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.rules.len(), 2);
        assert_eq!(cfg.rules[0].id.as_deref(), Some("id1"));
        assert_eq!(
            cfg.rules[0]
                .filter
                .as_ref()
                .and_then(|f| f.prefix.as_deref()),
            Some("documents/")
        );
        assert_eq!(cfg.rules[0].transitions.len(), 1);
        assert_eq!(cfg.rules[0].transitions[0].days, Some(100));
        assert_eq!(
            cfg.rules[0].transitions[0].storage_class.as_deref(),
            Some("ARCHIVE")
        );
        assert_eq!(
            cfg.rules[1].expiration.as_ref().and_then(|e| e.days),
            Some(10)
        );
        assert_eq!(
            cfg.rules[1]
                .abort_incomplete_multipart_upload
                .as_ref()
                .map(|a| a.days_after_initiation),
            Some(7)
        );

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: LifecycleConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.rules.len(), 2);
        Ok(())
    }

    #[test]
    fn test_bucket_policy_json_roundtrip() -> Result<()> {
        let json = r#"{
            "version": "2.0",
            "Statement": [{
                "Sid": "policy01",
                "Principal": {"qcs": ["qcs::cam::uin/100000000001:uin/100000000001"]},
                "Effect": "allow",
                "Action": ["name/cos:GetBucket"],
                "Resource": ["qcs::cos:ap-guangzhou:uid/1250000000:examplebucket-1250000000/*"]
            }]
        }"#;
        let policy: BucketPolicy = serde_json::from_str(json)?;
        assert_eq!(policy.version, "2.0");
        assert_eq!(policy.statement.len(), 1);
        assert_eq!(policy.statement[0].sid.as_deref(), Some("policy01"));
        assert_eq!(policy.statement[0].effect, "allow");
        assert_eq!(
            policy.statement[0].action,
            vec!["name/cos:GetBucket".to_string()]
        );

        // lowercase alias
        let lower =
            r#"{"version":"2.0","statement":[{"effect":"allow","action":["a"],"resource":["r"]}]}"#;
        let p2: BucketPolicy = serde_json::from_str(lower)?;
        assert_eq!(p2.statement[0].effect, "allow");

        let encoded = serde_json::to_string(&policy)?;
        assert!(encoded.contains("\"Statement\""));
        assert!(encoded.contains("\"version\""));
        Ok(())
    }
}
