//! 分块上传相关请求 / 响应类型
//!
//! 官方文档：
//! - [Initiate Multipart Upload](https://cloud.tencent.com/document/product/436/7746)
//! - [Upload Part](https://cloud.tencent.com/document/product/436/7750)
//! - [Upload Part - Copy](https://cloud.tencent.com/document/product/436/8287)
//! - [Complete Multipart Upload](https://cloud.tencent.com/document/product/436/7742)
//! - [Abort Multipart Upload](https://cloud.tencent.com/document/product/436/7740)
//! - [List Multipart Uploads](https://cloud.tencent.com/document/product/436/7736)
//! - [List Parts](https://cloud.tencent.com/document/product/436/7747)

use std::collections::BTreeMap;
use bon::Builder;
use bytes::Bytes;
use http::{HeaderMap, Method};
use tencent_cloud_cos_derive::CosOptions;
use crate::{
    AclHeaderOptions,
    CosResult,
    FromHttpResponse,
    FromResponseHeaders,
    header_string,
    service::Owner,
    CosError,
    CosRequest,
    CosResponse,
    RequestParts,
    Validate,
    ensure_in_range,
    helper::{cal_crc64, md5_base64, verify_crc64},
};
use super::{SseCHeaderOptions, SseHeaderOptions, SseRespHeaderEnum, detect_sse};
use super::ObjectService;

/// Initiate Multipart Upload 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7746>
///
/// `Content-Type` 为必选头部（将作为对象元数据保存）。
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
    fn from_http(_: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data: Self = quick_xml::de::from_reader(body.as_ref())?;
        data.sse = detect_sse(headers)?;
        Ok(data)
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
    /// 源对象字节范围，格式 `bytes=first-last`（0-based）；不指定则拷贝整个对象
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
    fn from_http(_: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data: Self = quick_xml::de::from_reader(body.as_ref())?;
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
}

impl CompletedPart {
    /// 构造一个已完成分块条目
    pub fn new(part_number: u32, etag: impl Into<String>) -> Self {
        Self {
            part_number,
            etag: etag.into(),
        }
    }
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
    pub return_body_result: Option<super::ReturnBodyResult>,

    /// 对象版本 ID（来自 `x-cos-version-id` 响应头）
    #[serde(skip)]
    pub version_id: Option<String>,

    /// SSE 加密类型（从响应头解析）
    #[serde(skip)]
    pub sse: Option<SseRespHeaderEnum>,
}

impl FromHttpResponse for CompleteMultipartUploadResult {
    fn from_http(_: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data: Self = quick_xml::de::from_reader(body.as_ref())?;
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

impl<'a> ObjectService<'a> {

    /// 初始化分块上传
    ///
    /// 对应 COS API: Initiate Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7746>
    ///
    /// 成功后返回 `UploadId`，用于后续 Upload Part / Complete / Abort。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `opt` - 元数据、ACL、SSE 等选项；`content_type` 为 COS 必选头部
    pub async fn initiate_multipart_upload(
        &self,
        key: impl Into<String>,
        opt: Option<InitiateMultipartUploadOptions>,
    ) -> CosResult<CosResponse<InitiateMultipartUploadResult>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut().append_key_only("uploads");

        let request = self.client.build_request(url, Method::POST, opt.as_ref())?;
        self.client.execute(request).await
    }


    /// 上传分块
    ///
    /// 对应 COS API: Upload Part
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7750>
    ///
    /// 分块编号范围 1–10000，单块大小 1MB–5GB（最后一块可小于 1MB）。
    /// 成功后的分块 ETag 在 [`CosResponse::headers`](crate::CosResponse::headers) 的 `etag` 字段中，
    /// Complete 时需原样提交。若 Initiate 时启用了服务端加密，[`UploadPartResponse::sse`]
    /// 会包含对应的 SSE 响应头。
    ///
    /// # Arguments
    /// * `key` - 与 Initiate 时相同的对象键
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `part_number` - 分块编号（1–10000）
    /// * `data` - 分块内容
    /// * `opt` - 可选限速、SSE-C 等
    ///
    /// 当 [`CosConfig::enable_crc`](crate::CosConfig::enable_crc) 为 `true` 时，会将本地
    /// 分块 CRC64 与响应头 `x-cos-hash-crc64ecma` 比对。
    pub async fn upload_part(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        data: impl Into<Bytes>,
        opt: Option<UploadPartOptions>,
    ) -> CosResult<CosResponse<UploadPartResponse>> {
        ensure_in_range(&part_number, 1..=10000, "part_number")?;

        let data = data.into();
        let local_crc = self.client.config.enable_crc.then(|| cal_crc64(&data));

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("partNumber", &part_number.to_string())
            .append_pair("uploadId", &upload_id.into());

        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        request.body = Some(data);
        let resp = self.client.execute(request).await?;
        if let Some(local_crc) = local_crc {
            verify_crc64(true, resp.headers.crc64, local_crc)?;
        }
        Ok(resp)
    }


    /// 分块拷贝
    ///
    /// 对应 COS API: Upload Part - Copy
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/8287>
    ///
    /// 将源对象（或其字节范围）复制为当前分块上传任务中的一个分块。
    /// 允许的分块大小为 1MB–5GB。
    ///
    /// # Arguments
    /// * `key` - 目标对象键（与 Initiate 时相同）
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `part_number` - 分块编号（1–10000）
    /// * `copy_source` - 源对象 URL（不含 `https://`），格式同 [`copy`](Self::copy)
    /// * `opt` - 字节范围、条件拷贝、SSE-C 等
    pub async fn upload_part_copy(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        part_number: u32,
        copy_source: impl Into<String>,
        opt: Option<UploadPartCopyOptions>,
    ) -> CosResult<CosResponse<CopyPartResult>> {
        ensure_in_range(&part_number, 1..=10000, "part_number")?;

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("partNumber", &part_number.to_string())
            .append_pair("uploadId", &upload_id.into());

        let mut request = self.client.build_request(url, Method::PUT, opt.as_ref())?;
        let headers = request.headers.get_or_insert_with(http::HeaderMap::new);
        headers.insert(
            "x-cos-copy-source",
            copy_source
                .into()
                .parse()
                .map_err(|e| CosError::InvalidConfig(format!("invalid x-cos-copy-source: {e}")))?,
        );
        self.client.execute(request).await
    }


    /// 完成分块上传
    ///
    /// 对应 COS API: Complete Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7742>
    ///
    /// 提交所有分块的 PartNumber 与 ETag 以合并为完整对象。
    /// SDK 会按 PartNumber 升序排序，并自动设置 `Content-MD5`。
    ///
    /// 可通过 [`CompleteMultipartUploadOptions::return_body`] 携带
    /// [ReturnBody](https://cloud.tencent.com/document/product/436/97529)；
    /// 结果在 [`CompleteMultipartUploadResult::return_body_result`]。
    ///
    /// # Arguments
    /// * `key` - 对象键
    /// * `upload_id` - Initiate 返回的 UploadId
    /// * `req` - 分块列表
    /// * `opt` - 禁止覆盖、分块数量限制、ReturnBody 等
    pub async fn complete_multipart_upload(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        mut req: CompleteMultipartUploadRequest,
        opt: Option<CompleteMultipartUploadOptions>,
    ) -> CosResult<CosResponse<CompleteMultipartUploadResult>> {
        req.validate()?;
        req.parts.sort_by_key(|p| p.part_number);

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());

        let mut parts = RequestParts::from_options(opt.as_ref())?;
        parts.set_xml_body(&req)?;
        let content_md5 = md5_base64(parts.body.as_deref().unwrap_or_default());
        parts.insert_header("content-md5", &content_md5)?;

        let request = CosRequest::builder()
            .url(url)
            .method(Method::POST)
            .headers(parts.headers)
            .query(parts.query)
            .maybe_body(parts.body)
            .build();

        self.client.execute(request).await
    }


    /// 舍弃分块上传
    ///
    /// 对应 COS API: Abort Multipart Upload
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7740>
    ///
    /// 删除已上传的分块并终止该 UploadId。成功时通常返回 HTTP 204。
    pub async fn abort_multipart_upload(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
    ) -> CosResult<CosResponse<()>> {
        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());
        let request = self.client.simple_request(url, Method::DELETE);
        self.client.execute(request).await
    }


    /// 列出进行中的分块上传
    ///
    /// 对应 COS API: List Multipart Uploads
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7736>
    ///
    /// 单次最多返回 1000 条。
    pub async fn list_multipart_uploads(
        &self,
        opt: Option<ListMultipartUploadsOptions>,
    ) -> CosResult<CosResponse<ListMultipartUploadsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let mut url = self.client.bucket_url()?.clone();
        url.query_pairs_mut().append_key_only("uploads");
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }


    /// 列出指定 UploadId 下已上传的分块
    ///
    /// 对应 COS API: List Parts
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/7747>
    ///
    /// 单次最多返回 1000 条。
    pub async fn list_parts(
        &self,
        key: impl Into<String>,
        upload_id: impl Into<String>,
        opt: Option<ListPartsOptions>,
    ) -> CosResult<CosResponse<ListPartsResult>> {
        if let Some(opt) = opt.as_ref() {
            opt.validate()?;
        }

        let mut url = self.client.make_bucket_url(&key.into())?;
        url.query_pairs_mut()
            .append_pair("uploadId", &upload_id.into());
        let request = self.client.build_request(url, Method::GET, opt.as_ref())?;
        self.client.execute(request).await
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CosResult, RequestParts};

    #[test]
    fn test_initiate_options_headers() -> CosResult<()> {
        let opt = InitiateMultipartUploadOptions::builder()
            .content_type("video/mp4")
            .cache_control("max-age=86400")
            .storage_class("STANDARD_IA")
            .forbid_overwrite(true)
            .acl(AclHeaderOptions::builder().x_cos_acl("public-read").build())
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers.get("content-type").unwrap(), "video/mp4");
        assert_eq!(parts.headers.get("cache-control").unwrap(), "max-age=86400");
        assert_eq!(
            parts.headers.get("x-cos-storage-class").unwrap(),
            "STANDARD_IA"
        );
        assert_eq!(parts.headers.get("x-cos-forbid-overwrite").unwrap(), "true");
        assert_eq!(parts.headers.get("x-cos-acl").unwrap(), "public-read");
        Ok(())
    }

    #[test]
    fn test_initiate_result_xml() -> CosResult<()> {
        let xml = r#"<InitiateMultipartUploadResult>
            <Bucket>examplebucket-1250000000</Bucket>
            <Key>exampleobject</Key>
            <UploadId>1585130821cbb7df1d11846c073ad648e8f33b087cec2381df437acdc833cf654b9ecc6361</UploadId>
        </InitiateMultipartUploadResult>"#;
        let result: InitiateMultipartUploadResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.bucket, "examplebucket-1250000000");
        assert_eq!(result.key, "exampleobject");
        assert_eq!(
            result.upload_id,
            "1585130821cbb7df1d11846c073ad648e8f33b087cec2381df437acdc833cf654b9ecc6361"
        );
        assert!(result.sse.is_none());
        Ok(())
    }

    #[test]
    fn test_complete_request_xml() -> CosResult<()> {
        let req = CompleteMultipartUploadRequest::builder()
            .parts(vec![
                CompletedPart::new(1, "\"etag1\""),
                CompletedPart::new(2, "\"etag2\""),
            ])
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert_eq!(
            xml,
            concat!(
                "<CompleteMultipartUpload>",
                "<Part><PartNumber>1</PartNumber><ETag>\"etag1\"</ETag></Part>",
                "<Part><PartNumber>2</PartNumber><ETag>\"etag2\"</ETag></Part>",
                "</CompleteMultipartUpload>",
            )
        );
        Ok(())
    }

    #[test]
    fn test_complete_result_xml() -> CosResult<()> {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <CompleteMultipartUploadResult>
            <Location>http://examplebucket-1250000000.cos.ap-beijing.myqcloud.com/exampleobject</Location>
            <Bucket>examplebucket-1250000000</Bucket>
            <Key>exampleobject</Key>
            <ETag>&quot;aa259a62513358f69e98e72e59856d88-3&quot;</ETag>
        </CompleteMultipartUploadResult>"#;
        let result: CompleteMultipartUploadResult = quick_xml::de::from_str(xml)?;
        assert_eq!(
            result.location,
            "http://examplebucket-1250000000.cos.ap-beijing.myqcloud.com/exampleobject"
        );
        assert_eq!(result.bucket, "examplebucket-1250000000");
        assert_eq!(result.key, "exampleobject");
        assert_eq!(result.etag, "\"aa259a62513358f69e98e72e59856d88-3\"");
        Ok(())
    }

    #[test]
    fn test_copy_part_result_xml() -> CosResult<()> {
        let xml = r#"<CopyPartResult>
            <ETag>"ba82b57cfdfda8bd17ad4e5879ebb4fe"</ETag>
            <LastModified>2017-09-04T04:45:45</LastModified>
        </CopyPartResult>"#;
        let result: CopyPartResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.etag, "\"ba82b57cfdfda8bd17ad4e5879ebb4fe\"");
        assert_eq!(result.last_modified, "2017-09-04T04:45:45");
        Ok(())
    }

    #[test]
    fn test_list_multipart_uploads_result_xml() -> CosResult<()> {
        let xml = r#"<ListMultipartUploadsResult>
            <Bucket>examplebucket-1250000000</Bucket>
            <KeyMarker/>
            <UploadIdMarker/>
            <MaxUploads>1000</MaxUploads>
            <Prefix/>
            <Delimiter>/</Delimiter>
            <IsTruncated>false</IsTruncated>
            <Upload>
                <Key>exampleobject</Key>
                <UploadId>upload-id-1</UploadId>
                <Initiator>
                   <ID>qcs::cam::uin/100000000001:uin/100000000001</ID>
                   <DisplayName>100000000001</DisplayName>
                </Initiator>
                <Owner>
                   <ID>qcs::cam::uin/100000000001:uin/100000000001</ID>
                   <DisplayName>100000000001</DisplayName>
                </Owner>
                <StorageClass>STANDARD</StorageClass>
                <Initiated>2023-10-13T04:25:26.000Z</Initiated>
            </Upload>
        </ListMultipartUploadsResult>"#;
        let result: ListMultipartUploadsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.bucket, "examplebucket-1250000000");
        assert!(!result.is_truncated);
        assert_eq!(result.max_uploads, 1000);
        assert_eq!(result.uploads.len(), 1);
        assert_eq!(result.uploads[0].key, "exampleobject");
        assert_eq!(result.uploads[0].upload_id, "upload-id-1");
        assert_eq!(result.uploads[0].storage_class, "STANDARD");
        assert_eq!(result.delimiter.as_deref(), Some("/"));
        Ok(())
    }

    #[test]
    fn test_list_parts_result_xml() -> CosResult<()> {
        let xml = r#"<ListPartsResult>
            <Bucket>examplebucket-1250000000</Bucket>
            <Key>exampleobject</Key>
            <UploadId>upload-id-1</UploadId>
            <Owner>
                <ID>1250000000</ID>
                <DisplayName>1250000000</DisplayName>
            </Owner>
            <PartNumberMarker>0</PartNumberMarker>
            <Initiator>
                <ID>qcs::cam::uin/100000000001:uin/100000000011</ID>
                <DisplayName>100000000011</DisplayName>
            </Initiator>
            <Part>
                <PartNumber>1</PartNumber>
                <LastModified>2020-03-25T10:07:14.000Z</LastModified>
                <ETag>"39270a968a357d24207e9911162507eb"</ETag>
                <Size>1048576</Size>
            </Part>
            <Part>
                <PartNumber>2</PartNumber>
                <LastModified>2020-03-25T10:07:13.000Z</LastModified>
                <ETag>"d899fbd1e06109ea2e4550f5751c88d6"</ETag>
                <Size>1048576</Size>
            </Part>
            <StorageClass>Standard</StorageClass>
            <MaxParts>1000</MaxParts>
            <IsTruncated>false</IsTruncated>
        </ListPartsResult>"#;
        let result: ListPartsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.key, "exampleobject");
        assert_eq!(result.parts.len(), 2);
        assert_eq!(result.parts[0].part_number, 1);
        assert_eq!(result.parts[0].size, 1048576);
        assert_eq!(result.parts[0].etag, "\"39270a968a357d24207e9911162507eb\"");
        assert!(!result.is_truncated);
        Ok(())
    }

    #[test]
    fn test_upload_part_options() -> CosResult<()> {
        let opt = UploadPartOptions::builder()
            .content_md5("OScKloo1fSQgfpkRFiUH6w==")
            .traffic_limit(819200)
            .psize_max(5 * 1024 * 1024)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.headers.get("content-md5").unwrap(),
            "OScKloo1fSQgfpkRFiUH6w=="
        );
        assert_eq!(parts.headers.get("x-cos-traffic-limit").unwrap(), "819200");
        assert_eq!(parts.headers.get("x-cos-psize-max").unwrap(), "5242880");
        Ok(())
    }

    #[test]
    fn test_list_multipart_uploads_options_query() -> CosResult<()> {
        let opt = ListMultipartUploadsOptions::builder()
            .prefix("example/")
            .delimiter("/")
            .max_uploads(10)
            .key_marker("a")
            .upload_id_marker("u1")
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.query.get("prefix").map(String::as_str),
            Some("example/")
        );
        assert_eq!(parts.query.get("delimiter").map(String::as_str), Some("/"));
        assert_eq!(
            parts.query.get("max-uploads").map(String::as_str),
            Some("10")
        );
        assert_eq!(parts.query.get("key-marker").map(String::as_str), Some("a"));
        assert_eq!(
            parts.query.get("upload-id-marker").map(String::as_str),
            Some("u1")
        );
        Ok(())
    }
}
