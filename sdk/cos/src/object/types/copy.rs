use std::collections::BTreeMap;

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;
use tencent_cloud_cos_derive::FromHttpResponse;

use super::SseHeaderOptions;
use crate::AclHeaderOptions;

/// PUT Object - Copy 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/10881>
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectCopyOptions {
    /// 元数据处理方式。枚举值：
    /// * `Copy`（默认）：复制源对象的元数据
    /// * `Replaced`：使用本次请求中指定的新元数据
    ///
    /// 当目标与源为同一对象时，即用户试图修改元数据，必须为 `Replaced`。
    #[builder(into)]
    #[cos(header = "x-cos-metadata-directive")]
    pub metadata_directive: Option<String>,

    /// 当源对象在指定时间后被修改则执行复制，否则返回 412（Precondition Failed）
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-if-modified-since")]
    pub if_modified_since: Option<String>,

    /// 当源对象在指定时间后未被修改则执行复制，否则返回 412（Precondition Failed）
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-if-unmodified-since")]
    pub if_unmodified_since: Option<String>,

    /// 当源对象的 ETag 与指定值一致则执行复制，否则返回 412（Precondition Failed）
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-if-match")]
    pub if_match: Option<String>,

    /// 当源对象的 ETag 与指定值不一致则执行复制，否则返回 412（Precondition Failed）
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-if-none-match")]
    pub if_none_match: Option<String>,

    /// 对象存储类型（STANDARD / STANDARD_IA / ARCHIVE 等），默认值`STANDARD`
    #[builder(into)]
    #[cos(header = "x-cos-storage-class")]
    pub storage_class: Option<String>,

    /// 标签处理方式。枚举值：
    /// * `Copy`（默认）：复制源对象的标签
    /// * `Replaced`：使用本次请求中 `tagging` 指定的新标签
    #[builder(into)]
    #[cos(header = "x-cos-tagging-directive")]
    pub tagging_directive: Option<String>,

    /// 对象的标签集合（当 `tagging_directive` 为 `Replaced` 时生效），
    /// 格式 `Key1=Value1&Key2=Value2`，Key 和 Value 需 URL 编码
    #[builder(into)]
    #[cos(header = "x-cos-tagging")]
    pub tagging: Option<String>,

    /// 针对未开启版本控制的存储桶，上传文件时，用于指定上传操作时是否禁止覆盖同名对象：
    /// * 不携带 `x-cos-forbid-overwrite` 头部或指定为 `false` 时，默认覆盖同名 Object；
    /// * 指定 `x-cos-forbid-overwrite` 为 `true` 时，表示禁止覆盖同名 Object。
    ///
    /// > 注意：
    /// > 当存储桶的版本控制是开启状态时，`x-cos-forbid-overwrite` 请求头部设置无效，即允许覆盖同名对象。
    #[cos(header = "x-cos-forbid-overwrite")]
    pub forbid_overwrite: Option<bool>,

    // —— 以下字段在 metadata_directive 为 Replaced 时生效 ——
    /// RFC 2616 中定义的缓存指令，将作为目标对象元数据保存
    #[builder(into)]
    #[cos(header = "cache-control")]
    pub cache_control: Option<String>,

    /// RFC 2616 中定义的文件名称，将作为目标对象元数据保存
    #[builder(into)]
    #[cos(header = "content-disposition")]
    pub content_disposition: Option<String>,

    /// RFC 2616 中定义的编码格式，将作为目标对象元数据保存
    #[builder(into)]
    #[cos(header = "content-encoding")]
    pub content_encoding: Option<String>,

    /// RFC 2616 中定义的内容类型（MIME），将作为目标对象元数据保存
    #[builder(into)]
    #[cos(header = "content-type")]
    pub content_type: Option<String>,

    /// RFC 2616 中定义的缓存失效时间，将作为目标对象元数据保存
    #[builder(into)]
    #[cos(header = "expires")]
    pub expires: Option<String>,

    /// 自定义元数据：每个键值对写入 `x-cos-meta-{key}` 请求头
    #[cos(header_prefix = "x-cos-meta-")]
    pub metadata: Option<BTreeMap<String, String>>,

    /// ACL 权限设置
    #[builder(into)]
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 服务端加密方式（SSE-COS / SSE-KMS / SSE-C 三选一）
    #[builder(into)]
    #[cos(flatten)]
    pub sse: Option<SseHeaderOptions>,

    /// 服务端加密算法，目前仅支持 AES256
    ///
    /// > 如果源对象使用了服务端加密且加密方式为 SSE-C 时，则需要指定来解密源对象
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-server-side-encryption-customer-algorithm")]
    pub source_sse_custom_algorithm: Option<String>,

    /// 服务端加密密钥的 Base64编码，例如`MDEyMzQ1Njc4OUFCQ0RFRjAxMjM0NTY3ODlBQkNERUY=`
    ///
    /// > 源对象使用 SSE-C 时，此头部是必选项
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-server-side-encryption-customer-key")]
    pub source_sse_custom_key: Option<String>,

    /// 服务端加密密钥的 MD5哈希值，使用 Base64 编码。
    /// 例如 `U5L61r7jcwdNvT7frmUG8g==`
    ///
    /// > 源对象使用 SSE-C 时，此头部是必选项
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-server-side-encryption-customer-key-md5")]
    pub source_sse_custom_key_md5: Option<String>,
}

/// PUT Object - Copy 响应体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/10881>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "CopyObjectResult")]
pub struct CopyObjectResult {
    /// 对象的 ETag，为对象内容的 MD5 摘要
    #[serde(rename = "ETag", default)]
    pub etag: String,

    /// 对象的 CRC64 值
    #[serde(rename = "CRC64", default)]
    pub crc64: u64,

    /// 对象最后修改时间（ISO 8601 格式）
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// 对象的版本 ID（仅当目标存储桶启用版本控制时返回）
    #[serde(rename = "VersionId", default)]
    pub version_id: Option<String>,
}
