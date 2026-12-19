//! 分块上传请求 / 响应类型

use std::collections::BTreeMap;

use bon::Builder;
use bytes::Bytes;
use http::HeaderMap;
use tencent_cloud_cos_derive::CosOptions;

use super::super::{
    ReturnBodyResult, SseCHeaderOptions, SseHeaderOptions, SseRespHeaderEnum, detect_sse,
};
use crate::{
    AclHeaderOptions, CosResponse, CosResult, FromHttpResponse, FromResponseHeaders,
    from_xml_response, header_string, helper::crc64_combine, service::Owner,
};

/// Initiate Multipart Upload 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7746>
///
/// `Content-Type` 为必选头部（将作为对象元数据保存）。未指定时 SDK 默认
/// `application/octet-stream`。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct InitiateMultipartUploadOptions {
    /// RFC 2616 缓存指令，将作为对象元数据保存
    #[builder(into)]
    #[cos(header = "cache-control")]
    pub cache_control: Option<String>,

    /// RFC 2616 文件名称，将作为对象元数据保存
    #[builder(into)]
    #[cos(header = "content-disposition")]
    pub content_disposition: Option<String>,

    /// RFC 2616 编码格式，将作为对象元数据保存
    #[builder(into)]
    #[cos(header = "content-encoding")]
    pub content_encoding: Option<String>,

    /// RFC 2616 内容类型（MIME），将作为对象元数据保存。**COS 要求必填。**
    #[builder(into)]
    #[cos(header = "content-type")]
    pub content_type: Option<String>,

    /// RFC 2616 缓存失效时间，将作为对象元数据保存
    #[builder(into)]
    #[cos(header = "expires")]
    pub expires: Option<String>,

    /// 自定义元数据：每个键值对写入 `x-cos-meta-{key}` 请求头
    #[cos(header_prefix = "x-cos-meta-")]
    pub metadata: Option<BTreeMap<String, String>>,

    /// 对象存储类型，默认 `STANDARD`
    #[builder(into)]
    #[cos(header = "x-cos-storage-class")]
    pub storage_class: Option<String>,

    /// 对象标签集合，最多 10 个（`Key1=Value1&Key2=Value2`），Key/Value 需 URL 编码
    #[builder(into)]
    #[cos(header = "x-cos-tagging")]
    pub tagging: Option<String>,

    /// 未开启版本控制时，是否禁止覆盖同名对象
    #[cos(header = "x-cos-forbid-overwrite")]
    pub forbid_overwrite: Option<bool>,

    /// ACL 权限设置
    #[builder(into)]
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 服务端加密方式（SSE-COS / SSE-KMS / SSE-C 三选一）
    #[builder(into)]
    #[cos(flatten)]
    pub sse: Option<SseHeaderOptions>,
}

impl InitiateMultipartUploadOptions {
    /// 官方 REST 将 `Content-Type` 标为必选。未指定或为空时默认 `application/octet-stream`。
    pub(crate) fn with_required_content_type(mut self) -> Self {
        if self.content_type.as_deref().is_none_or(str::is_empty) {
            self.content_type = Some("application/octet-stream".into());
        }
        self
    }
}

/// Initiate Multipart Upload 响应体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7746>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "InitiateMultipartUploadResult")]
pub struct InitiateMultipartUploadResult {
    /// 目标存储桶
    #[serde(rename = "Bucket", default)]
    pub bucket: String,

    /// 目标对象键
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 后续 Upload Part / Complete / Abort 使用的 UploadId
    #[serde(rename = "UploadId", default)]
    pub upload_id: String,

    /// SSE 加密类型（从响应头解析，无加密时为 `None`）
    #[serde(skip)]
    pub sse: Option<SseRespHeaderEnum>,
}

impl FromHttpResponse for InitiateMultipartUploadResult {
    fn from_http(status: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data: Self = from_xml_response(status, body.as_ref())?;
        data.sse = detect_sse(headers)?;
        Ok(data)
    }
}

/// 本地文件中待上传的一段字节区间（用于 [`ObjectService::upload_part_file`](crate::object::ObjectService::upload_part_file)）
#[derive(Debug, Clone, Copy)]
pub struct FilePartRange {
    /// 起始字节偏移（含）
    pub offset: u64,
    /// 区间长度（字节）
    pub size: u64,
}

impl FilePartRange {
    /// 构造文件分块区间
    pub fn new(offset: u64, size: u64) -> Self {
        Self { offset, size }
    }
}

/// Upload Part 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7750>
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct UploadPartOptions {
    /// 请求体内容的 MD5（Base64），用于完整性校验
    #[builder(into)]
    #[cos(header = "content-md5")]
    pub content_md5: Option<String>,

    /// 内容类型
    #[builder(into)]
    #[cos(header = "content-type")]
    pub content_type: Option<String>,

    /// 本分块上传限速值（bit/s），范围 819200–838860800，即800Kb/s-800Mb/s，如果超出该范围将返回400错误
    #[cos(header = "x-cos-traffic-limit")]
    pub traffic_limit: Option<u32>,

    /// 限定上传分块大小最大值（Byte）
    #[cos(header = "x-cos-psize-max")]
    pub psize_max: Option<u64>,

    /// 限定上传分块大小最小值（Byte）
    #[cos(header = "x-cos-psize-min")]
    pub psize_min: Option<u64>,

    /// 初始化时使用了 SSE-C 时，上传分块需携带相同的加密算法与密钥
    #[builder(into)]
    #[cos(flatten)]
    pub sse_c: Option<SseCHeaderOptions>,
}

/// Upload Part 响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7750>
///
/// 响应体为空。分块 ETag / CRC64 等通用头在 [`CosResponse::headers`](crate::CosResponse::headers)；
/// 若 Initiate 时启用了服务端加密，响应会带上对应的 SSE 专用头。
#[derive(Debug, Clone, Default, FromResponseHeaders)]
pub struct UploadPartResponse {
    /// SSE 加密类型（自动识别），无加密时为 `None`
    #[cos(skip)]
    pub sse: Option<SseRespHeaderEnum>,
}

impl FromHttpResponse for UploadPartResponse {
    fn from_http(_: u16, headers: &HeaderMap, _: Bytes) -> CosResult<Self> {
        let mut data = Self::from_headers(headers)?;
        data.sse = detect_sse(headers)?;
        Ok(data)
    }
}

/// Upload Part - Copy 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8287>
///
/// `x-cos-copy-source` 由 API 方法参数传入，不在此选项中。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct UploadPartCopyOptions {
    /// 源对象字节范围，格式 `bytes=first-last`（0-based）；不指定则拷贝整个对象。
    ///
    /// 也可用 [`Self::with_byte_range`] / [`crate::format_range`] 构造。
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-range")]
    pub copy_source_range: Option<String>,

    /// 当源对象在指定时间后被修改则执行，否则 412
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-if-modified-since")]
    pub copy_source_if_modified_since: Option<String>,

    /// 当源对象在指定时间后未被修改则执行，否则 412
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-if-unmodified-since")]
    pub copy_source_if_unmodified_since: Option<String>,

    /// 当源对象 ETag 与给定值一致则执行，否则 412
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-if-match")]
    pub copy_source_if_match: Option<String>,

    /// 当源对象 ETag 与给定值不一致则执行，否则 412
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-if-none-match")]
    pub copy_source_if_none_match: Option<String>,

    /// 源对象使用 SSE-C 时解密所需算法
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-server-side-encryption-customer-algorithm")]
    pub source_sse_custom_algorithm: Option<String>,

    /// 源对象 SSE-C 密钥 Base64
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-server-side-encryption-customer-key")]
    pub source_sse_custom_key: Option<String>,

    /// 源对象 SSE-C 密钥 MD5（Base64）
    #[builder(into)]
    #[cos(header = "x-cos-copy-source-server-side-encryption-customer-key-md5")]
    pub source_sse_custom_key_md5: Option<String>,
}

impl UploadPartCopyOptions {
    /// 设置源对象单一字节 Range（含端点）；`end = None` 表示拷贝到源对象末尾。
    pub fn with_byte_range(mut self, start: u64, end: Option<u64>) -> Self {
        self.copy_source_range = Some(crate::format_range(start, end));
        self
    }
}

/// Upload Part - Copy 响应体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8287>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "CopyPartResult")]
pub struct CopyPartResult {
    /// 分块 ETag
    #[serde(rename = "ETag", default)]
    pub etag: String,

    /// 分块最后修改时间（GMT）
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// 源对象版本 ID（源桶启用版本控制时返回，来自响应头 `x-cos-copy-source-version-id`）
    #[serde(skip)]
    pub copy_source_version_id: Option<String>,
}

impl FromHttpResponse for CopyPartResult {
    fn from_http(status: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data: Self = from_xml_response(status, body.as_ref())?;
        data.copy_source_version_id = header_string(headers, "x-cos-copy-source-version-id");
        Ok(data)
    }
}

/// Complete Multipart Upload 中单个分块信息
#[derive(Debug, Clone, Builder, serde::Serialize)]
pub struct CompletedPart {
    /// 块编号（1–10000）
    #[serde(rename = "PartNumber")]
    pub part_number: u32,

    /// Upload Part / Upload Part - Copy 返回的 ETag（通常带双引号）
    #[builder(into)]
    #[serde(rename = "ETag")]
    pub etag: String,

    /// 分块 CRC64（不写入 Complete 请求 XML；供 complete 时合并校验）
    #[serde(skip)]
    pub crc64: Option<u64>,

    /// 分块字节长度（不写入 XML；从第二块起合并 CRC 时必需）
    #[serde(skip)]
    pub size: Option<u64>,
}

impl CompletedPart {
    /// 构造一个已完成分块条目（不含 CRC；complete 时跳过整对象 CRC 合并）
    pub fn new(part_number: u32, etag: impl Into<String>) -> Self {
        Self {
            part_number,
            etag: etag.into(),
            crc64: None,
            size: None,
        }
    }

    /// 附带分块 CRC 与长度，供 [`ObjectService::complete_multipart_upload`](crate::object::ObjectService::complete_multipart_upload) 合并校验
    pub fn with_integrity(mut self, crc64: u64, size: u64) -> Self {
        self.crc64 = Some(crc64);
        self.size = Some(size);
        self
    }

    /// 从 Upload Part 响应构造（自动带上 ETag / CRC64 / 长度）
    pub fn from_upload_part(
        part_number: u32,
        data_len: u64,
        resp: &CosResponse<UploadPartResponse>,
    ) -> Self {
        Self {
            part_number,
            etag: resp.headers.etag.clone().unwrap_or_default(),
            crc64: resp.headers.crc64,
            size: Some(data_len),
        }
    }
}

/// 按 PartNumber 顺序合并各分块 CRC；任一分块缺 CRC，或第二块起缺 size 时返回 `None`
pub(crate) fn combine_completed_part_crcs(parts: &[CompletedPart]) -> Option<u64> {
    let first = parts.first()?;
    let mut acc = first.crc64?;
    for part in parts.iter().skip(1) {
        acc = crc64_combine(acc, part.crc64?, part.size?);
    }
    Some(acc)
}

/// Complete Multipart Upload 请求体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7742>
///
/// SDK 在发送前会按 `PartNumber` 升序排序。
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "CompleteMultipartUpload")]
pub struct CompleteMultipartUploadRequest {
    /// 各分块的 PartNumber 与 ETag
    #[serde(rename = "Part")]
    pub parts: Vec<CompletedPart>,
}

/// Complete Multipart Upload 请求选项（请求头）
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct CompleteMultipartUploadOptions {
    /// 未开启版本控制时，是否禁止覆盖同名对象
    #[cos(header = "x-cos-forbid-overwrite")]
    pub forbid_overwrite: Option<bool>,

    /// 限定上传分块数量最大值
    #[cos(header = "x-cos-pnum-max")]
    pub pnum_max: Option<u32>,

    /// 限定上传分块数量最小值
    #[cos(header = "x-cos-pnum-min")]
    pub pnum_min: Option<u32>,

    /// ReturnBody 模板的 Base64 编码（可用 [`crate::object::encode_return_body`] 生成）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/97529>
    #[builder(into)]
    #[cos(header = "x-cos-return-body")]
    pub return_body: Option<String>,

    /// Complete 时图片处理（`Pic-Operations` JSON）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115609>
    #[cfg(feature = "ci")]
    #[builder(into)]
    #[cos(header = "pic-operations")]
    pub pic_operations: Option<crate::ci::PicOperations>,
}

/// Complete Multipart Upload 响应体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7742>
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename = "CompleteMultipartUploadResult")]
pub struct CompleteMultipartUploadResult {
    /// 对象访问位置
    #[serde(rename = "Location", default)]
    pub location: String,

    /// 目标存储桶
    #[serde(rename = "Bucket", default)]
    pub bucket: String,

    /// 对象键
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 合并后对象的 ETag
    #[serde(rename = "ETag", default)]
    pub etag: String,

    /// 请求携带 ReturnBody 时返回；见 [ReturnBody](https://cloud.tencent.com/document/product/436/97529)
    #[serde(rename = "ReturnBodyResult", default)]
    pub return_body_result: Option<ReturnBodyResult>,

    /// 对象版本 ID（来自 `x-cos-version-id` 响应头）
    #[serde(skip)]
    pub version_id: Option<String>,

    /// SSE 加密类型（从响应头解析）
    #[serde(skip)]
    pub sse: Option<SseRespHeaderEnum>,
}

impl FromHttpResponse for CompleteMultipartUploadResult {
    fn from_http(status: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data: Self = from_xml_response(status, body.as_ref())?;
        data.version_id = header_string(headers, "x-cos-version-id");
        data.sse = detect_sse(headers)?;
        Ok(data)
    }
}

/// List Multipart Uploads 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7736>
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ListMultipartUploadsOptions {
    /// 定界符，用于分组 CommonPrefixes
    #[builder(into)]
    #[cos(query = "delimiter")]
    pub delimiter: Option<String>,

    /// 返回值编码格式，合法值：`url`
    #[builder(into)]
    #[cos(query = "encoding-type")]
    pub encoding_type: Option<String>,

    /// 限定返回的 Object key 前缀
    #[builder(into)]
    #[cos(query = "prefix")]
    pub prefix: Option<String>,

    /// 最大返回数量，1–1000，默认 1000
    #[cos(query = "max-uploads")]
    pub max_uploads: Option<u32>,

    /// 与 `upload_id_marker` 一起使用的 key 分页标记
    #[builder(into)]
    #[cos(query = "key-marker")]
    pub key_marker: Option<String>,

    /// 与 `key_marker` 一起使用的 UploadId 分页标记
    #[builder(into)]
    #[cos(query = "upload-id-marker")]
    pub upload_id_marker: Option<String>,
}

/// List Multipart Uploads 响应体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7736>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListMultipartUploadsResult")]
pub struct ListMultipartUploadsResult {
    /// 存储桶名称
    #[serde(rename = "Bucket", default)]
    pub bucket: String,

    /// 编码类型
    #[serde(rename = "EncodingType", default)]
    pub encoding_type: Option<String>,

    /// 请求中的 key-marker
    #[serde(rename = "KeyMarker", default)]
    pub key_marker: String,

    /// 请求中的 upload-id-marker
    #[serde(rename = "UploadIdMarker", default)]
    pub upload_id_marker: String,

    /// 下一页 key 起点（截断时返回）
    #[serde(rename = "NextKeyMarker", default)]
    pub next_key_marker: Option<String>,

    /// 下一页 UploadId 起点（截断时返回）
    #[serde(rename = "NextUploadIdMarker", default)]
    pub next_upload_id_marker: Option<String>,

    /// 最大返回数量
    #[serde(rename = "MaxUploads", default)]
    pub max_uploads: u32,

    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,

    /// 定界符
    #[serde(rename = "Delimiter", default)]
    pub delimiter: Option<String>,

    /// 进行中的分块上传列表
    #[serde(rename = "Upload", default)]
    pub uploads: Vec<MultipartUpload>,

    /// 公共前缀列表
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<MultipartCommonPrefix>,
}

impl ListMultipartUploadsResult {
    /// 当 `EncodingType` 为 `url` 时，解码对象键、前缀、分页标记等字段
    pub(crate) fn decode_url_encoding(&mut self) -> CosResult<()> {
        if !crate::helper::is_url_encoding(self.encoding_type.as_deref()) {
            return Ok(());
        }
        crate::helper::decode_url_encoded_field(&mut self.key_marker)?;
        crate::helper::decode_opt_url_encoded_field(&mut self.next_key_marker)?;
        crate::helper::decode_url_encoded_field(&mut self.prefix)?;
        crate::helper::decode_opt_url_encoded_field(&mut self.delimiter)?;
        for upload in &mut self.uploads {
            crate::helper::decode_url_encoded_field(&mut upload.key)?;
        }
        for prefix in &mut self.common_prefixes {
            crate::helper::decode_url_encoded_field(&mut prefix.prefix)?;
        }
        Ok(())
    }
}

/// 进行中的分块上传条目
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MultipartUpload {
    /// 对象键
    #[serde(rename = "Key", default)]
    pub key: String,

    /// UploadId
    #[serde(rename = "UploadId", default)]
    pub upload_id: String,

    /// 存储类型
    #[serde(rename = "StorageClass", default)]
    pub storage_class: String,

    /// 发起者
    #[serde(rename = "Initiator", default)]
    pub initiator: Owner,

    /// 所有者
    #[serde(rename = "Owner", default)]
    pub owner: Owner,

    /// 初始化时间
    #[serde(rename = "Initiated", default)]
    pub initiated: String,
}

/// List Multipart Uploads 的公共前缀
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct MultipartCommonPrefix {
    /// 前缀
    #[serde(rename = "Prefix", default)]
    pub prefix: String,
}

/// List Parts 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7747>
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ListPartsOptions {
    /// 返回值编码方式
    #[builder(into)]
    #[cos(query = "encoding-type")]
    pub encoding_type: Option<String>,

    /// 单次返回最大条目数，1–1000，默认 1000
    #[cos(query = "max-parts")]
    pub max_parts: Option<u32>,

    /// 分页标记：列出该 PartNumber 之后的分块
    #[builder(into)]
    #[cos(query = "part-number-marker")]
    pub part_number_marker: Option<String>,
}

/// List Parts 响应体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7747>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "ListPartsResult")]
pub struct ListPartsResult {
    /// 存储桶名称
    #[serde(rename = "Bucket", default)]
    pub bucket: String,

    /// 编码类型
    #[serde(rename = "EncodingType", default)]
    pub encoding_type: Option<String>,

    /// 对象键
    #[serde(rename = "Key", default)]
    pub key: String,

    /// UploadId
    #[serde(rename = "UploadId", default)]
    pub upload_id: String,

    /// 发起者
    #[serde(rename = "Initiator", default)]
    pub initiator: Owner,

    /// 所有者
    #[serde(rename = "Owner", default)]
    pub owner: Owner,

    /// 存储类型
    #[serde(rename = "StorageClass", default)]
    pub storage_class: String,

    /// 请求中的 part-number-marker
    #[serde(rename = "PartNumberMarker", default)]
    pub part_number_marker: String,

    /// 下一页起点（截断时返回）
    #[serde(rename = "NextPartNumberMarker", default)]
    pub next_part_number_marker: Option<String>,

    /// 最大返回数量
    #[serde(rename = "MaxParts", default)]
    pub max_parts: u32,

    /// 是否截断
    #[serde(rename = "IsTruncated", default)]
    pub is_truncated: bool,

    /// 已上传分块列表
    #[serde(rename = "Part", default)]
    pub parts: Vec<UploadedPart>,
}

impl ListPartsResult {
    /// 当 `EncodingType` 为 `url` 时，解码对象键
    pub(crate) fn decode_url_encoding(&mut self) -> CosResult<()> {
        if !crate::helper::is_url_encoding(self.encoding_type.as_deref()) {
            return Ok(());
        }
        crate::helper::decode_url_encoded_field(&mut self.key)
    }
}

/// 已上传分块信息
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct UploadedPart {
    /// 块编号
    #[serde(rename = "PartNumber", default)]
    pub part_number: u32,

    /// 最后修改时间
    #[serde(rename = "LastModified", default)]
    pub last_modified: String,

    /// ETag
    #[serde(rename = "ETag", default)]
    pub etag: String,

    /// 分块大小（Byte）
    #[serde(rename = "Size", default)]
    pub size: u64,
}
