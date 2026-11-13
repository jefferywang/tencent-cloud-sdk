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

/// 创建存储桶时的配置体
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
    /// 过期规则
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
    /// 终止未完成分片上传
    pub abort_incomplete_multipart_upload: Option<AbortIncompleteMultipartUpload>,

    /// 非当前版本过期
    #[serde(
        rename = "NoncurrentVersionExpiration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 非当前版本过期规则
    pub noncurrent_version_expiration: Option<NoncurrentVersionExpiration>,

    /// 非当前版本转换（可多条）
    #[builder(default)]
    #[serde(
        rename = "NoncurrentVersionTransition",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// 非当前版本转换规则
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
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    #[builder(into)]
    #[serde(
        rename = "PrefixNotEquals",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 对象键前缀不等于该值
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
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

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
    /// 是否删除过期删除标记
    pub expired_object_delete_marker: Option<bool>,
}

/// 当前版本存储类型转换
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LifecycleTransition {
    /// 日期（ISO8601）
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
    /// 存储类型
    pub storage_class: Option<String>,

    /// 基于访问时间的规则（与 Days 互斥）
    #[serde(
        rename = "AccessFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 访问频率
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
    /// 非当前版本天数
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
    /// 非当前版本天数
    pub noncurrent_days: Option<i32>,

    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 存储类型
    pub storage_class: Option<String>,

    #[serde(
        rename = "AccessFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 访问频率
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

/// 防盗链配置（PUT / GET Bucket referer 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/32492>
/// - GET：<https://cloud.tencent.com/document/product/436/32493>
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "RefererConfiguration")]
pub struct RefererConfiguration {
    /// 是否开启防盗链：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status")]
    pub status: String,

    /// 防盗链类型：`Black-List` / `White-List`
    #[builder(into)]
    #[serde(rename = "RefererType")]
    pub referer_type: String,

    /// 生效域名列表（前缀匹配，支持通配符 `*`、端口、IP）
    #[serde(rename = "DomainList")]
    pub domain_list: RefererDomainList,

    /// 是否允许空 Referer：`Allow` / `Deny`，默认 `Deny`
    #[builder(into)]
    #[serde(
        rename = "EmptyReferConfiguration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub empty_refer_configuration: Option<String>,
}

/// 防盗链域名列表
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct RefererDomainList {
    /// 单条生效域名，如 `www.qq.com`、`192.168.1.2:8080`、`*.qq.com`
    #[builder(default)]
    #[serde(rename = "Domain", default)]
    pub domains: Vec<String>,
}

/// 静态网站配置（PUT / GET Bucket website 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/31930>
/// - GET：<https://cloud.tencent.com/document/product/436/31929>
///
/// 配置 XML 不超过 64KB；PUT 为覆盖写。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "WebsiteConfiguration")]
pub struct WebsiteConfiguration {
    /// 索引文档（必选）
    #[serde(rename = "IndexDocument")]
    pub index_document: WebsiteIndexDocument,

    /// 将所有请求重定向到指定协议（仅支持 `https`）
    #[serde(
        rename = "RedirectAllRequestsTo",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub redirect_all_requests_to: Option<WebsiteRedirectAllRequestsTo>,

    /// 是否忽略 HTML 扩展名：`Enabled` / `Disabled`，默认 `Disabled`
    #[serde(
        rename = "AutoAddressing",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_addressing: Option<WebsiteAutoAddressing>,

    /// 错误文档
    #[serde(
        rename = "ErrorDocument",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub error_document: Option<WebsiteErrorDocument>,

    /// 重定向规则（最多 100 条）
    #[serde(
        rename = "RoutingRules",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub routing_rules: Option<WebsiteRoutingRules>,
}

/// 索引文档
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteIndexDocument {
    /// 索引文档后缀，如 `index.html`
    #[builder(into)]
    #[serde(rename = "Suffix")]
    pub suffix: String,
}

/// 全站重定向
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRedirectAllRequestsTo {
    /// 目标协议，只能为 `https`
    #[builder(into)]
    #[serde(rename = "Protocol", default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
}

/// 是否忽略 HTML 扩展名
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteAutoAddressing {
    /// `Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// 错误文档
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteErrorDocument {
    /// 通用错误文档对象键
    #[builder(into)]
    #[serde(rename = "Key", default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// 命中错误文档时是否保留原 HTTP 状态码：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(
        rename = "OriginalHttpStatus",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub original_http_status: Option<String>,

    /// 404 是否展示公益页面：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(
        rename = "Charity404",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub charity_404: Option<String>,
}

/// 重定向规则列表
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRoutingRules {
    /// 单条规则（最多 100）
    #[builder(default)]
    #[serde(rename = "RoutingRule", default)]
    pub rules: Vec<WebsiteRoutingRule>,
}

/// 单条网站重定向规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRoutingRule {
    /// 匹配条件
    #[serde(rename = "Condition")]
    pub condition: WebsiteRoutingCondition,

    /// 重定向目标
    #[serde(rename = "Redirect")]
    pub redirect: WebsiteRoutingRedirect,
}

/// 重定向条件（`HttpErrorCodeReturnedEquals` 与 `KeyPrefixEquals` 必选其一）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRoutingCondition {
    /// 匹配的 4XX 错误码，如 403、404
    #[serde(
        rename = "HttpErrorCodeReturnedEquals",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 匹配的 HTTP 错误码
    pub http_error_code_returned_equals: Option<i32>,

    /// 对象键前缀匹配
    #[builder(into)]
    #[serde(
        rename = "KeyPrefixEquals",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 键前缀等于
    pub key_prefix_equals: Option<String>,
}

/// 重定向目标（`ReplaceKeyWith` 与 `ReplaceKeyPrefixWith` 必选其一）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct WebsiteRoutingRedirect {
    /// 目标协议，只能为 `https`
    #[builder(into)]
    #[serde(rename = "Protocol", default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,

    /// 替换整个对象键
    #[builder(into)]
    #[serde(
        rename = "ReplaceKeyWith",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 替换键为
    pub replace_key_with: Option<String>,

    /// 仅替换匹配到的前缀（需配合 `KeyPrefixEquals`）
    #[builder(into)]
    #[serde(
        rename = "ReplaceKeyPrefixWith",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 替换键前缀为
    pub replace_key_prefix_with: Option<String>,

    /// URL 是否跟随替换：`Enabled` / `Disabled`，默认 `Enabled`
    #[builder(into)]
    #[serde(
        rename = "URLRedirect",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub url_redirect: Option<String>,
}

/// 智能分层配置（PUT / GET Bucket IntelligentTiering 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/48348>
/// - GET：<https://cloud.tencent.com/document/product/436/48349>
///
/// `id = "default"` 为低频层规则（开启智能分层）；其它 id 为归档 / 深度归档规则。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "IntelligentTieringConfiguration")]
pub struct IntelligentTieringConfiguration {
    /// 规则名称；低频层固定为 `default`
    #[builder(into)]
    #[serde(rename = "Id")]
    pub id: String,

    /// `Enabled` / `Disabled`；`default` 规则仅支持 `Enabled`
    #[builder(into)]
    #[serde(rename = "Status")]
    pub status: String,

    /// 筛选条件（仅非 `default` 规则）
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<IntelligentTieringFilter>,

    /// 沉降层配置（可多条）
    #[builder(default)]
    #[serde(rename = "Tiering", default)]
    pub tierings: Vec<IntelligentTieringTiering>,
}

/// 智能分层对象筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct IntelligentTieringFilter {
    /// 前缀（与 [`and`](Self::and) 二选一场景见文档）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 组合筛选（前缀 + 多标签）
    #[serde(rename = "And", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<IntelligentTieringAndOperator>,
}

/// 智能分层组合筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct IntelligentTieringAndOperator {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// 标签列表

    #[builder(default)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<IntelligentTieringTag>,
}

/// 智能分层标签筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct IntelligentTieringTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

/// 智能分层沉降配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct IntelligentTieringTiering {
    /// 目标层：`INFREQUENT` / `ARCHIVE_ACCESS` / `DEEP_ARCHIVE_ACCESS`
    #[builder(into)]
    #[serde(rename = "AccessTier")]
    pub access_tier: String,

    /// 连续无访问天数
    #[serde(rename = "Days")]
    pub days: i32,

    /// 访问次数阈值阈值（低频层规则使用，默认 1）
    #[serde(
        rename = "RequestFrequent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub request_frequent: Option<i32>,
}

/// LIST Bucket IntelligentTiering Configurations 响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/106783>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListBucketIntelligentTieringConfigurationOutput")]
pub struct ListBucketIntelligentTieringConfigurations {
    /// 全部智能分层规则（含 `default`）
    #[serde(rename = "IntelligentTieringConfiguration", default)]
    pub configurations: Vec<IntelligentTieringConfiguration>,
}

/// 清单任务配置（PUT / GET / POST Bucket inventory 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/33707>
/// - GET：<https://cloud.tencent.com/document/product/436/33705>
/// - POST（一次性）：<https://cloud.tencent.com/document/product/436/83382>
///
/// 周期性清单（PUT）需设置 [`is_enabled`](Self::is_enabled) 与 [`schedule`](Self::schedule)；
/// 一次性清单（POST）不得携带这两项。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "InventoryConfiguration")]
pub struct InventoryConfiguration {
    /// 清单任务名称，与查询参数 `id` 对应
    #[builder(into)]
    #[serde(rename = "Id")]
    pub id: String,

    /// 是否启用；周期性清单必填，一次性清单禁止携带
    #[serde(rename = "IsEnabled", default, skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,

    /// 结果投递目标
    #[serde(rename = "Destination")]
    pub destination: InventoryDestination,

    /// 执行周期；周期性清单必填，一次性清单禁止携带
    #[serde(rename = "Schedule", default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<InventorySchedule>,

    /// 对象筛选条件
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<InventoryFilter>,

    /// 是否包含对象版本：`All` / `Current`
    #[builder(into)]
    #[serde(rename = "IncludedObjectVersions")]
    pub included_object_versions: String,

    /// 清单结果可选字段
    #[serde(
        rename = "OptionalFields",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub optional_fields: Option<InventoryOptionalFields>,
}

/// 清单结果投递目标
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryDestination {
    /// COS 存储桶投递配置
    #[serde(rename = "COSBucketDestination")]
    pub cos_bucket_destination: InventoryCosBucketDestination,
}

/// 清单结果存放的 COS 存储桶信息
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryCosBucketDestination {
    /// 结果文件格式，如 `CSV`
    #[builder(into)]
    #[serde(rename = "Format")]
    pub format: String,

    /// 目标桶所有者 UIN
    #[builder(into)]
    #[serde(rename = "AccountId", default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,

    /// 目标桶，六段式 QCS，如 `qcs::cos:ap-guangzhou::examplebucket-1250000000`
    #[builder(into)]
    #[serde(rename = "Bucket")]
    pub bucket: String,

    /// 结果文件前缀（COS 会自动在其后追加 `/`）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 服务端加密选项
    #[serde(
        rename = "Encryption",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub encryption: Option<InventoryEncryption>,
}

/// 清单结果加密配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryEncryption {
    /// COS 托管密钥加密（SSE-COS），空节点即可
    #[serde(rename = "SSE-COS", default, skip_serializing_if = "Option::is_none")]
    pub sse_cos: Option<InventorySseCos>,
}

/// SSE-COS 空节点
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InventorySseCos {}

/// 清单任务周期
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventorySchedule {
    /// `Daily` / `Weekly` / `Monthly`
    #[builder(into)]
    #[serde(rename = "Frequency")]
    pub frequency: String,

    /// 按月产出时的日期（1–28）
    #[serde(
        rename = "MonthlyDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub monthly_date: Option<i32>,
}

/// 清单对象筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryFilter {
    /// 对象前缀（无标签时直接放在 Filter 下）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 前缀 + 标签组合筛选
    #[serde(rename = "And", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<InventoryAndOperator>,

    /// 对象创建时间范围
    #[serde(rename = "Period", default, skip_serializing_if = "Option::is_none")]
    pub period: Option<InventoryPeriod>,
}

/// 清单组合筛选（前缀 + 标签）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryAndOperator {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// 标签列表

    #[builder(default)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<InventoryTag>,
}

/// 清单标签筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

/// 清单对象创建时间范围（秒级时间戳）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryPeriod {
    /// 开始时间
    #[builder(into)]
    #[serde(rename = "StartTime", default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// 结束时间

    #[builder(into)]
    #[serde(rename = "EndTime", default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
}

/// 清单结果可选字段列表
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct InventoryOptionalFields {
    /// 如 `Size`、`ETag`、`Tag`、`x-cos-meta-*`
    #[builder(default)]
    #[serde(rename = "Field", default)]
    pub fields: Vec<String>,
}

/// List Bucket Inventory Configurations 请求选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ListInventoryOptions {
    /// 分页标记（上一页返回的 `NextContinuationToken`）
    #[builder(into)]
    #[cos(query = "continuation-token")]
    pub continuation_token: Option<String>,
}

/// List Bucket Inventory Configurations 响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/33706>
///
/// 每页最多 100 条；`is_truncated = true` 时用 [`next_continuation_token`](Self::next_continuation_token)
/// 继续请求。
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListInventoryConfigurationResult")]
pub struct ListInventoryConfigurationResult {
    /// 本页清单任务
    #[serde(rename = "InventoryConfiguration", default)]
    pub configurations: Vec<InventoryConfiguration>,

    /// 是否还有下一页
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 当前页标记（对应请求中的 continuation-token）
    #[serde(rename = "ContinuationToken", default)]
    pub continuation_token: Option<String>,

    /// 下一页标记
    #[serde(rename = "NextContinuationToken", default)]
    pub next_continuation_token: Option<String>,
}

/// POST Bucket inventory 响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/83382>
#[derive(Debug, Clone, Default, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "PostInventoryResult")]
pub struct PostInventoryResult {
    /// 一次性清单任务 JobId
    #[serde(rename = "JobId", default)]
    pub job_id: String,
}

/// 版本控制配置（PUT / GET Bucket versioning 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/19889>
/// - GET：<https://cloud.tencent.com/document/product/436/19888>
///
/// 从未启用时 GET 响应可能不含 `Status`。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "VersioningConfiguration")]
pub struct VersioningConfiguration {
    /// `Enabled` / `Suspended`；未启用过时为 `None`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// 存储桶复制配置（PUT / GET Bucket replication 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/19223>
/// - GET：<https://cloud.tencent.com/document/product/436/19222>
///
/// 源/目标桶均需已开启版本控制；PUT 为覆盖写，最多 1000 条规则。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ReplicationConfiguration")]
pub struct ReplicationConfiguration {
    /// 发起者身份，如 `qcs::cam::uin/100000000001:uin/100000000001`
    #[builder(into)]
    #[serde(rename = "Role")]
    pub role: String,

    /// 复制规则列表
    #[builder(default)]
    #[serde(rename = "Rule", default)]
    pub rules: Vec<ReplicationRule>,
}

/// 单条存储桶复制规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationRule {
    /// 规则 ID
    #[builder(into)]
    #[serde(rename = "ID", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 是否生效：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,

    /// 优先级（1–1000）；全部规则必须都带或都不带，值不可重复
    #[serde(rename = "Priority", default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,

    /// 对象前缀（可直接挂在 Rule 下）
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 前缀 / 标签筛选
    #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<ReplicationFilter>,

    /// 目标存储桶
    #[serde(rename = "Destination")]
    pub destination: ReplicationDestination,

    /// 是否同步删除标记
    #[serde(
        rename = "DeleteMarkerReplication",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub delete_marker_replication: Option<ReplicationDeleteMarkerReplication>,

    /// 额外筛选条件（如是否复制 KMS 加密对象）
    #[serde(
        rename = "SourceSelectionCriteria",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_selection_criteria: Option<ReplicationSourceSelectionCriteria>,
}

/// 复制对象筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationFilter {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// 组合条件

    #[serde(rename = "And", default, skip_serializing_if = "Option::is_none")]
    pub and: Option<ReplicationAndOperator>,
}

/// 复制组合筛选（前缀 + 多标签）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationAndOperator {
    /// 对象键前缀
    #[builder(into)]
    #[serde(rename = "Prefix", default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,

    /// 最多 10 个；使用标签后删除标记同步须为 `Disabled`
    #[builder(default)]
    #[serde(rename = "Tag", default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<ReplicationTag>,
}

/// 复制标签筛选
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationTag {
    /// 键名
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,
    /// 值

    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

/// 复制目标
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationDestination {
    /// 目标桶 QCS，如 `qcs::cos:ap-guangzhou::destinationbucket-1250000000`
    #[builder(into)]
    #[serde(rename = "Bucket")]
    pub bucket: String,

    /// 目标存储类型，如 `STANDARD`、`STANDARD_IA`
    #[builder(into)]
    #[serde(
        rename = "StorageClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 存储类型
    pub storage_class: Option<String>,

    /// 复制 KMS 对象时的密钥配置
    #[serde(
        rename = "EncryptionConfiguration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub encryption_configuration: Option<ReplicationEncryptionConfiguration>,
}

/// 复制目标 KMS 配置
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationEncryptionConfiguration {
    /// KMS 密钥 ID
    #[builder(into)]
    #[serde(
        rename = "ReplicaKmsKeyID",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub replica_kms_key_id: Option<String>,
}

/// 是否同步删除标记
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationDeleteMarkerReplication {
    /// `Enabled` / `Disabled`，默认 `Enabled`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// 复制源对象额外条件
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationSourceSelectionCriteria {
    /// 是否复制 KMS 加密对象
    #[serde(
        rename = "SseKmsEncryptedObjects",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sse_kms_encrypted_objects: Option<ReplicationSseKmsEncryptedObjects>,
}

/// 是否复制 KMS 加密对象
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ReplicationSseKmsEncryptedObjects {
    /// `Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// 访问日志配置（PUT / GET Bucket logging 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/17054>
/// - GET：<https://cloud.tencent.com/document/product/436/17053>
///
/// 无 [`logging_enabled`](Self::logging_enabled) 子节点表示关闭日志。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "BucketLoggingStatus")]
pub struct BucketLoggingStatus {
    /// 日志投递配置；`None` 表示关闭
    #[serde(
        rename = "LoggingEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub logging_enabled: Option<LoggingEnabled>,
}

/// 日志投递目标
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct LoggingEnabled {
    /// 目标存储桶名（同账号同地域）
    #[builder(into)]
    #[serde(rename = "TargetBucket")]
    pub target_bucket: String,

    /// 日志前缀路径
    #[builder(into)]
    #[serde(rename = "TargetPrefix")]
    pub target_prefix: String,
}

/// 全球加速配置（PUT / GET Bucket accelerate 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/38869>
/// - GET：<https://cloud.tencent.com/document/product/436/38868>
///
/// 开启后只能暂停，不能关闭；从未启用时 GET 可能不含 `Status`。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "AccelerateConfiguration")]
pub struct AccelerateConfiguration {
    /// `Enabled` / `Suspended`
    #[builder(into)]
    #[serde(rename = "Status", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,

    /// 加速类型，一般为 `COS`（仅 GET 常见）
    #[builder(into)]
    #[serde(rename = "Type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

/// 默认加密配置（PUT / GET Bucket encryption 的 XML 体）
///
/// 官方文档：
/// - PUT：<https://cloud.tencent.com/document/product/436/40136>
/// - GET：<https://cloud.tencent.com/document/product/436/40137>
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ServerSideEncryptionConfiguration")]
pub struct ServerSideEncryptionConfiguration {
    /// 加密规则（通常一条）
    #[builder(default)]
    #[serde(rename = "Rule", default)]
    pub rules: Vec<ServerSideEncryptionRule>,
}

/// 单条默认加密规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ServerSideEncryptionRule {
    /// 默认服务端加密配置
    #[serde(rename = "ApplyServerSideEncryptionByDefault")]
    pub apply_server_side_encryption_by_default: ApplyServerSideEncryptionByDefault,
}

/// 默认服务端加密参数
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct ApplyServerSideEncryptionByDefault {
    /// `AES256` / `SM4` / `KMS`
    #[builder(into)]
    #[serde(rename = "SSEAlgorithm")]
    pub sse_algorithm: String,

    /// KMS 用户主密钥 CMK（`SSEAlgorithm = KMS` 时可选）
    #[builder(into)]
    #[serde(
        rename = "KMSMasterKeyID",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub kms_master_key_id: Option<String>,

    /// KMS 加密算法：`AES256` / `SM4`（仅 PUT，默认 AES256）
    #[builder(into)]
    #[serde(
        rename = "KMSAlgorithm",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub kms_algorithm: Option<String>,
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
    /// 恢复状态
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

    #[test]
    fn test_referer_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<RefererConfiguration>",
            "<Status>Enabled</Status>",
            "<RefererType>White-List</RefererType>",
            "<DomainList>",
            "<Domain>*.qq.com</Domain>",
            "<Domain>*.qcloud.com</Domain>",
            "</DomainList>",
            "<EmptyReferConfiguration>Allow</EmptyReferConfiguration>",
            "</RefererConfiguration>",
        );
        let cfg: RefererConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.status, "Enabled");
        assert_eq!(cfg.referer_type, "White-List");
        assert_eq!(cfg.domain_list.domains, vec!["*.qq.com", "*.qcloud.com"]);
        assert_eq!(cfg.empty_refer_configuration.as_deref(), Some("Allow"));

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: RefererConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.domain_list.domains.len(), 2);
        assert_eq!(again.empty_refer_configuration.as_deref(), Some("Allow"));
        Ok(())
    }

    #[test]
    fn test_website_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<WebsiteConfiguration>",
            "<IndexDocument><Suffix>index.html</Suffix></IndexDocument>",
            "<RedirectAllRequestsTo><Protocol>https</Protocol></RedirectAllRequestsTo>",
            "<ErrorDocument><Key>pages/error.html</Key></ErrorDocument>",
            "<RoutingRules>",
            "<RoutingRule>",
            "<Condition><HttpErrorCodeReturnedEquals>404</HttpErrorCodeReturnedEquals></Condition>",
            "<Redirect><ReplaceKeyWith>pages/404.html</ReplaceKeyWith></Redirect>",
            "</RoutingRule>",
            "<RoutingRule>",
            "<Condition><KeyPrefixEquals>article/</KeyPrefixEquals></Condition>",
            "<Redirect>",
            "<Protocol>https</Protocol>",
            "<ReplaceKeyPrefixWith>archived/</ReplaceKeyPrefixWith>",
            "</Redirect>",
            "</RoutingRule>",
            "</RoutingRules>",
            "</WebsiteConfiguration>",
        );
        let cfg: WebsiteConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.index_document.suffix, "index.html");
        assert_eq!(
            cfg.redirect_all_requests_to
                .as_ref()
                .and_then(|r| r.protocol.as_deref()),
            Some("https")
        );
        assert_eq!(
            cfg.error_document.as_ref().and_then(|e| e.key.as_deref()),
            Some("pages/error.html")
        );
        let rules = cfg.routing_rules.as_ref().unwrap();
        assert_eq!(rules.rules.len(), 2);
        assert_eq!(
            rules.rules[0].condition.http_error_code_returned_equals,
            Some(404)
        );
        assert_eq!(
            rules.rules[1].redirect.replace_key_prefix_with.as_deref(),
            Some("archived/")
        );

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: WebsiteConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.routing_rules.as_ref().unwrap().rules.len(), 2);
        Ok(())
    }

    #[test]
    fn test_intelligent_tiering_xml_roundtrip() -> Result<()> {
        let default_xml = concat!(
            "<IntelligentTieringConfiguration>",
            "<Id>default</Id>",
            "<Status>Enabled</Status>",
            "<Tiering>",
            "<AccessTier>INFREQUENT</AccessTier>",
            "<Days>30</Days>",
            "<RequestFrequent>1</RequestFrequent>",
            "</Tiering>",
            "</IntelligentTieringConfiguration>",
        );
        let default_cfg: IntelligentTieringConfiguration = quick_xml::de::from_str(default_xml)?;
        assert_eq!(default_cfg.id, "default");
        assert_eq!(default_cfg.tierings[0].access_tier, "INFREQUENT");
        assert_eq!(default_cfg.tierings[0].days, 30);
        assert_eq!(default_cfg.tierings[0].request_frequent, Some(1));

        let archive_xml = concat!(
            "<IntelligentTieringConfiguration>",
            "<Id>rule1</Id>",
            "<Status>Enabled</Status>",
            "<Filter><Prefix>folder1/</Prefix></Filter>",
            "<Tiering>",
            "<AccessTier>ARCHIVE_ACCESS</AccessTier>",
            "<Days>100</Days>",
            "</Tiering>",
            "<Tiering>",
            "<AccessTier>DEEP_ARCHIVE_ACCESS</AccessTier>",
            "<Days>200</Days>",
            "</Tiering>",
            "</IntelligentTieringConfiguration>",
        );
        let archive: IntelligentTieringConfiguration = quick_xml::de::from_str(archive_xml)?;
        assert_eq!(archive.id, "rule1");
        assert_eq!(
            archive.filter.as_ref().and_then(|f| f.prefix.as_deref()),
            Some("folder1/")
        );
        assert_eq!(archive.tierings.len(), 2);

        let list_xml = format!(
            "<ListBucketIntelligentTieringConfigurationOutput>{default_xml}{archive_xml}</ListBucketIntelligentTieringConfigurationOutput>"
        );
        let list: ListBucketIntelligentTieringConfigurations = quick_xml::de::from_str(&list_xml)?;
        assert_eq!(list.configurations.len(), 2);
        assert_eq!(list.configurations[0].id, "default");
        assert_eq!(list.configurations[1].id, "rule1");
        Ok(())
    }

    #[test]
    fn test_inventory_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<InventoryConfiguration>",
            "<Id>list1</Id>",
            "<IsEnabled>true</IsEnabled>",
            "<Destination>",
            "<COSBucketDestination>",
            "<Format>CSV</Format>",
            "<AccountId>100000000001</AccountId>",
            "<Bucket>qcs::cos:ap-guangzhou::examplebucket-1250000000</Bucket>",
            "<Prefix>list1</Prefix>",
            "<Encryption><SSE-COS/></Encryption>",
            "</COSBucketDestination>",
            "</Destination>",
            "<Schedule><Frequency>Daily</Frequency></Schedule>",
            "<Filter>",
            "<Prefix>myPrefix</Prefix>",
            "<Period><StartTime>1568688761</StartTime><EndTime>1568688762</EndTime></Period>",
            "</Filter>",
            "<IncludedObjectVersions>All</IncludedObjectVersions>",
            "<OptionalFields>",
            "<Field>Size</Field>",
            "<Field>ETag</Field>",
            "</OptionalFields>",
            "</InventoryConfiguration>",
        );
        let cfg: InventoryConfiguration = quick_xml::de::from_str(xml)?;
        assert_eq!(cfg.id, "list1");
        assert_eq!(cfg.is_enabled, Some(true));
        assert_eq!(cfg.destination.cos_bucket_destination.format, "CSV");
        assert!(
            cfg.destination
                .cos_bucket_destination
                .encryption
                .as_ref()
                .and_then(|e| e.sse_cos.as_ref())
                .is_some()
        );
        assert_eq!(
            cfg.schedule.as_ref().map(|s| s.frequency.as_str()),
            Some("Daily")
        );
        assert_eq!(
            cfg.filter.as_ref().and_then(|f| f.prefix.as_deref()),
            Some("myPrefix")
        );
        assert_eq!(
            cfg.optional_fields.as_ref().map(|f| f.fields.len()),
            Some(2)
        );

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: InventoryConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.id, "list1");
        assert_eq!(again.is_enabled, Some(true));
        Ok(())
    }

    #[test]
    fn test_list_inventory_and_post_result_xml() -> Result<()> {
        let list_xml = concat!(
            "<ListInventoryConfigurationResult>",
            "<InventoryConfiguration>",
            "<Id>list1</Id>",
            "<IsEnabled>true</IsEnabled>",
            "<Destination><COSBucketDestination>",
            "<Format>CSV</Format>",
            "<Bucket>qcs::cos:ap-beijing::examplebucket-1250000000</Bucket>",
            "</COSBucketDestination></Destination>",
            "<Schedule><Frequency>Daily</Frequency></Schedule>",
            "<IncludedObjectVersions>All</IncludedObjectVersions>",
            "</InventoryConfiguration>",
            "<IsTruncated>false</IsTruncated>",
            "</ListInventoryConfigurationResult>",
        );
        let list: ListInventoryConfigurationResult = quick_xml::de::from_str(list_xml)?;
        assert_eq!(list.configurations.len(), 1);
        assert!(!list.is_truncated);

        let post_xml = "<PostInventoryResult><JobId>job-123</JobId></PostInventoryResult>";
        let post: PostInventoryResult = quick_xml::de::from_str(post_xml)?;
        assert_eq!(post.job_id, "job-123");
        Ok(())
    }

    #[test]
    fn test_versioning_configuration_xml_roundtrip() -> Result<()> {
        let enabled: VersioningConfiguration = quick_xml::de::from_str(
            "<VersioningConfiguration><Status>Enabled</Status></VersioningConfiguration>",
        )?;
        assert_eq!(enabled.status.as_deref(), Some("Enabled"));

        let empty: VersioningConfiguration =
            quick_xml::de::from_str("<VersioningConfiguration></VersioningConfiguration>")?;
        assert_eq!(empty.status, None);

        let encoded = quick_xml::se::to_string(&VersioningConfiguration {
            status: Some("Suspended".into()),
        })?;
        assert!(encoded.contains("<Status>Suspended</Status>"));
        Ok(())
    }

    #[test]
    fn test_replication_configuration_xml_roundtrip() -> Result<()> {
        let xml = concat!(
            "<ReplicationConfiguration>",
            "<Role>qcs::cam::uin/100000000001:uin/100000000001</Role>",
            "<Rule>",
            "<Status>Enabled</Status>",
            "<ID>RuleId_01</ID>",
            "<Prefix>testPrefix</Prefix>",
            "<Priority>1</Priority>",
            "<Destination>",
            "<Bucket>qcs::cos:ap-guangzhou::destinationbucket-1250000000</Bucket>",
            "<StorageClass>STANDARD</StorageClass>",
            "</Destination>",
            "</Rule>",
            "</ReplicationConfiguration>",
        );
        let cfg: ReplicationConfiguration = quick_xml::de::from_str(xml)?;
        assert!(cfg.role.contains("100000000001"));
        assert_eq!(cfg.rules.len(), 1);
        assert_eq!(cfg.rules[0].id.as_deref(), Some("RuleId_01"));
        assert_eq!(cfg.rules[0].prefix.as_deref(), Some("testPrefix"));
        assert_eq!(cfg.rules[0].priority, Some(1));

        let encoded = quick_xml::se::to_string(&cfg)?;
        let again: ReplicationConfiguration = quick_xml::de::from_str(&encoded)?;
        assert_eq!(
            again.rules[0].destination.storage_class.as_deref(),
            Some("STANDARD")
        );
        Ok(())
    }

    #[test]
    fn test_logging_accelerate_encryption_xml_roundtrip() -> Result<()> {
        let logging_xml = concat!(
            "<BucketLoggingStatus>",
            "<LoggingEnabled>",
            "<TargetBucket>examplebucket-1250000000</TargetBucket>",
            "<TargetPrefix>prefix/</TargetPrefix>",
            "</LoggingEnabled>",
            "</BucketLoggingStatus>",
        );
        let logging: BucketLoggingStatus = quick_xml::de::from_str(logging_xml)?;
        assert_eq!(
            logging
                .logging_enabled
                .as_ref()
                .map(|e| e.target_bucket.as_str()),
            Some("examplebucket-1250000000")
        );

        let off: BucketLoggingStatus =
            quick_xml::de::from_str("<BucketLoggingStatus></BucketLoggingStatus>")?;
        assert!(off.logging_enabled.is_none());

        let accel: AccelerateConfiguration = quick_xml::de::from_str(
            "<AccelerateConfiguration><Status>Enabled</Status><Type>COS</Type></AccelerateConfiguration>",
        )?;
        assert_eq!(accel.status.as_deref(), Some("Enabled"));
        assert_eq!(accel.r#type.as_deref(), Some("COS"));

        let enc_xml = concat!(
            "<ServerSideEncryptionConfiguration>",
            "<Rule><ApplyServerSideEncryptionByDefault>",
            "<SSEAlgorithm>AES256</SSEAlgorithm>",
            "</ApplyServerSideEncryptionByDefault></Rule>",
            "</ServerSideEncryptionConfiguration>",
        );
        let enc: ServerSideEncryptionConfiguration = quick_xml::de::from_str(enc_xml)?;
        assert_eq!(enc.rules.len(), 1);
        assert_eq!(
            enc.rules[0]
                .apply_server_side_encryption_by_default
                .sse_algorithm,
            "AES256"
        );
        Ok(())
    }
}
