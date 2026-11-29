//! 软链接（Symlink）类型
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/109082>

use std::collections::BTreeMap;

use bon::Builder;
use tencent_cloud_cos_derive::{CosOptions, FromHttpResponse, FromResponseHeaders};

use crate::AclHeaderOptions;

/// PUT Symlink 请求选项
///
/// `x-cos-symlink-target` 由 [`ObjectService::put_symlink`](crate::object::ObjectService::put_symlink)
/// 的 `target` 参数写入，不在此结构体中。
///
/// 创建时可同时设置 ACL（同 PUT Object ACL 头部）、存储类型等。
/// 软链接只能为标准存储：`STANDARD` 或 `MAZ_STANDARD`。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectPutSymlinkOptions {
    /// ACL 权限设置
    #[builder(into)]
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 自定义元数据：每个键值对写入 `x-cos-meta-{key}` 请求头
    #[cos(header_prefix = "x-cos-meta-")]
    pub metadata: Option<BTreeMap<String, String>>,

    /// 对象存储类型，仅支持 `STANDARD` / `MAZ_STANDARD`，默认 `STANDARD`
    #[builder(into)]
    #[cos(header = "x-cos-storage-class")]
    pub storage_class: Option<String>,

    /// Content-Type；未指定时默认按源对象后缀推断
    #[builder(into)]
    #[cos(header = "content-type")]
    pub content_type: Option<String>,

    /// 对象标签（`Key1=Value1&Key2=Value2`，需先 URL 编码）
    #[builder(into)]
    #[cos(header = "x-cos-tagging")]
    pub tagging: Option<String>,

    /// 禁止覆盖同名对象（`x-cos-forbid-overwrite`）
    #[builder(into)]
    #[cos(header = "x-cos-forbid-overwrite")]
    pub forbid_overwrite: Option<bool>,
}

/// PUT Symlink 响应（来自响应头）
#[derive(Debug, Clone, Default, FromResponseHeaders, FromHttpResponse)]
#[cos(from_http = "headers")]
pub struct ObjectPutSymlinkResponse {
    /// 对象 ETag（软链接本身路径的 MD5）
    #[cos(header = "etag")]
    pub etag: Option<String>,

    /// 存储类型（`STANDARD` 或 `MAZ_STANDARD`）
    #[cos(header = "x-cos-storage-class")]
    pub storage_class: Option<String>,

    /// 对象版本 ID（桶开启版本控制时）
    #[cos(header = "x-cos-version-id")]
    pub version_id: Option<String>,
}

/// GET Symlink 请求选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectGetSymlinkOptions {
    /// 软链接版本 ID（桶开启版本控制时）
    #[builder(into)]
    #[cos(query = "versionId")]
    pub version_id: Option<String>,
}

/// GET Symlink 响应（来自响应头）
#[derive(Debug, Clone, Default, FromResponseHeaders, FromHttpResponse)]
#[cos(from_http = "headers")]
pub struct ObjectGetSymlinkResponse {
    /// 源对象存储路径（`x-cos-symlink-target`）
    #[cos(header = "x-cos-symlink-target")]
    pub symlink_target: String,

    /// 软链接本身的 ETag
    #[cos(header = "etag")]
    pub etag: Option<String>,

    /// 软链接最后修改时间
    #[cos(header = "last-modified")]
    pub last_modified: Option<String>,

    /// Content-Type
    #[cos(header = "content-type")]
    pub content_type: Option<String>,

    /// 软链接内容的 CRC64
    #[cos(header = "x-cos-hash-crc64ecma")]
    pub crc64: Option<u64>,

    /// 对象版本 ID
    #[cos(header = "x-cos-version-id")]
    pub version_id: Option<String>,
}
