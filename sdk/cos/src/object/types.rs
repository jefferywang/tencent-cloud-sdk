use std::collections::BTreeMap;

use bon::Builder;
use bytes::Bytes;
use http::HeaderMap;
use tencent_cloud_cos_derive::CosOptions;

use crate::{
    AclHeaderOptions, CosResult, FromHttpResponse, FromResponseHeaders, RequestOptions,
    RequestParts, service::Owner,
};

/// SSE 响应头部（三选一，根据响应头自动判别）
///
/// 判别逻辑：
/// - 存在 `x-cos-server-side-encryption-customer-algorithm` → [`SseC`](Self::SseC)
/// - 存在 `x-cos-server-side-encryption-cos-kms-key-id` → [`SseKms`](Self::SseKms)
/// - 存在 `x-cos-server-side-encryption` → [`SseCos`](Self::SseCos)
/// - 以上都不存在 → 未加密（外层 `Option` 为 `None`）
#[derive(Debug, Clone)]
pub enum SseRespHeaderEnum {
    /// SSE-COS 响应头部
    SseCos(SseCosRespHeaders),

    /// SSE-KMS 响应头部
    SseKms(SseKmsRespHeaders),

    /// SSE-C 响应头部
    SseC(SseCRespHeaders),
}

/// SSE-COS 响应头部
#[derive(Debug, Clone, Default, FromResponseHeaders)]
pub struct SseCosRespHeaders {
    /// 当上传对象时使用了 SSE-COS，或者下载经过 SSE-COS 加密的对象时，请求的响应均会返回此头部，用于表明对象上传时使用的服务端加密算法。
    #[cos(header = "x-cos-server-side-encryption")]
    pub encryption: Option<String>,
}

/// SSE-KMS 响应头部
#[derive(Debug, Clone, Default, FromResponseHeaders)]
pub struct SseKmsRespHeaders {
    /// 当上传对象时使用了 SSE-KMS，或者下载经过 SSE-KMS 加密的对象时，请求的响应均会返回此头部，用于表明对象上传时使用的服务端加密算法。
    #[cos(header = "x-cos-server-side-encryption")]
    pub encryption: Option<String>,

    /// 返回 KMS（密钥管理系统）的用户主密钥 CMK。如未指定，则返回 COS 默认创建的 CMK。
    #[cos(header = "x-cos-server-side-encryption-cos-kms-key-id")]
    pub kms_key_id: Option<String>,
}

/// SSE-C 响应头部
#[derive(Debug, Clone, Default, FromResponseHeaders)]
pub struct SseCRespHeaders {
    /// 当上传对象时使用了 SSE-C，或者下载经过 SSE-C 加密的对象时，请求的响应均会返回此头部，用于表明对象上传时使用的服务端加密算法。
    #[cos(header = "x-cos-server-side-encryption-customer-algorithm")]
    pub customer_algorithm: Option<String>,

    /// 对象上传时使用的服务端加密密钥的 MD5 哈希值，使用 Base64 编码。例如`U5L61r7jcwdNvT7frmUG8g==`。
    #[cos(header = "x-cos-server-side-encryption-customer-key-md5")]
    pub customer_key_md5: Option<String>,
}

impl crate::FromResponseHeaders for SseRespHeaderEnum {
    fn from_headers(headers: &http::HeaderMap) -> CosResult<Self> {
        // SSE-C：特征 header 是 customer-algorithm
        if headers.contains_key("x-cos-server-side-encryption-customer-algorithm") {
            return Ok(Self::SseC(crate::FromResponseHeaders::from_headers(
                headers,
            )?));
        }
        // SSE-KMS：特征 header 是 kms-key-id
        if headers.contains_key("x-cos-server-side-encryption-cos-kms-key-id") {
            return Ok(Self::SseKms(crate::FromResponseHeaders::from_headers(
                headers,
            )?));
        }
        // SSE-COS：有通用 encryption header
        Ok(Self::SseCos(crate::FromResponseHeaders::from_headers(
            headers,
        )?))
    }
}

/// SSE 响应头部检测辅助函数
///
/// 根据响应头中 SSE 相关的特征头判别加密类型，返回 `Some` 或 `None`。
pub fn detect_sse(headers: &http::HeaderMap) -> CosResult<Option<SseRespHeaderEnum>> {
    if headers.contains_key("x-cos-server-side-encryption")
        || headers.contains_key("x-cos-server-side-encryption-customer-algorithm")
    {
        Ok(Some(crate::FromResponseHeaders::from_headers(headers)?))
    } else {
        Ok(None)
    }
}

/// 下载对象的选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectGetOptions {
    /// Range 下载范围。RFC 2616 中定义的字节范围，范围值必须使用 bytes=first-last 格式且仅支持单一范围，
    /// 不支持多重范围。first 和 last 都是基于0开始的偏移量。
    #[builder(into)]
    #[cos(header = "range")]
    pub range: Option<String>,

    /// If-Modified-Since。
    /// 当对象在指定时间后被修改，则返回对象，否则返回 HTTP 状态码为304（Not Modified）
    #[builder(into)]
    #[cos(header = "if-modified-since")]
    pub if_modified_since: Option<String>,

    /// If-Unmodified-Since。
    /// 当对象在指定时间后未被修改，则返回对象，否则返回 HTTP 状态码为412（Precondition Failed）
    #[builder(into)]
    #[cos(header = "if-unmodified-since")]
    pub if_unmodified_since: Option<String>,

    /// If-Match。
    /// 当对象的 ETag 与指定的值一致，则返回对象，否则返回 HTTP 状态码为412（Precondition Failed）
    #[builder(into)]
    #[cos(header = "if-match")]
    pub if_match: Option<String>,

    /// If-None-Match。
    /// 当对象的 ETag 与指定的值不一致，则返回对象，否则返回 HTTP 状态码为304（Not Modified）
    #[builder(into)]
    #[cos(header = "if-none-match")]
    pub if_none_match: Option<String>,

    /// x-cos-traffic-limit。
    /// 针对本次下载进行流量控制的限速值，必须为数字，单位默认为 bit/s。限速值设置范围为819200 - 838860800，即800Kb/s - 800Mb/s，
    /// 如果超出该范围将返回400错误
    #[cos(header = "x-cos-traffic-limit")]
    pub traffic_limit: Option<u32>,

    /// 设置响应中的 Cache-Control 头部的值
    #[builder(into)]
    #[cos(query = "response-cache-control")]
    pub response_cache_control: Option<String>,

    /// 重写响应 Content-Disposition
    #[builder(into)]
    #[cos(query = "response-content-disposition")]
    pub response_content_disposition: Option<String>,

    /// 重写响应 Content-Encoding
    #[builder(into)]
    #[cos(query = "response-content-encoding")]
    pub response_content_encoding: Option<String>,

    /// 重写响应 Content-Language
    #[builder(into)]
    #[cos(query = "response-content-language")]
    pub response_content_language: Option<String>,

    /// 重写响应 Content-Type
    #[builder(into)]
    #[cos(query = "response-content-type")]
    pub response_content_type: Option<String>,

    /// 重写响应 Expires
    #[builder(into)]
    #[cos(query = "response-expires")]
    pub response_expires: Option<String>,

    /// 版本 ID
    #[builder(into)]
    #[cos(query = "versionId")]
    pub version_id: Option<String>,

    /// CI 数据万象处理参数（ci-process 查询参数）
    #[builder(into)]
    #[cos(query = "ci-process")]
    pub ci_process: Option<String>,

    /// SSE-C 服务端加密专用头部（下载 SSE-C 对象时必填；不可使用 SSE-COS / SSE-KMS 头）
    #[builder(into)]
    #[cos(flatten)]
    pub sse_c: Option<SseCHeaderOptions>,
}

/// SSE-COS 服务端加密专用头部
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct SseCosHeaderOptions {
    /// 服务端加密算法。
    ///
    /// 使用 SSE-COS 时指定为：AES256 或 SM4。
    /// * `AES256` 代表使用 SSE-COS 模式，加密算法为 AES256。
    /// * `SM4` 代表使用 SSE-COS 模式，加密算法为 SM4。
    ///
    /// > 上传或复制对象时携带此头部则使用 SSE-COS 加密；下载对象时不能指定此头部。
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption")]
    pub encryption: Option<String>,
}

/// SSE-KMS 服务端加密专用头部
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct SseKmsHeaderOptions {
    /// 固定为 `cos/kms`。
    ///
    /// > 上传或复制对象时携带；下载对象时不能指定此头部。
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption")]
    pub encryption: Option<String>,

    /// 当 x-cos-server-side-encryption 值为 `cos/kms` 时，用于指定 KMS 加密算法，支持值：`AES256`、`SM4`。
    /// 如不指定，则默认使用 AES256 算法。
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-cos-kms-algorithm")]
    pub kms_algorithm: Option<String>,

    /// 当 x-cos-server-side-encryption 值为 cos/kms 时，用于指定 KMS 的用户主密钥 CMK，如不指定，
    /// 则使用 COS 默认创建的 CMK，更多详细信息可参见 [SSE-KMS 加密](https://cloud.tencent.com/document/product/436/18145#sse-kms-.E5.8A.A0.E5.AF.86)
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-cos-kms-key-id")]
    pub kms_key_id: Option<String>,

    /// 当 x-cos-server-side-encryption 值为 `cos/kms` 时，用于指定加密上下文，值为 JSON 格式加密上下文键值对的 Base64 编码。
    /// 例如`eyJhIjoiYXNkZmEiLCJiIjoiMTIzMzIxIn0=`
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-context")]
    pub context: Option<String>,
}

/// SSE-C 服务端加密专用头部
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct SseCHeaderOptions {
    /// SSE-C模式加密算法，目前支持 AES256、SM4（新增）
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-customer-algorithm")]
    pub customer_algorithm: Option<String>,

    /// 服务端加密密钥的 Base64 编码。
    /// 例如`MDEyMzQ1Njc4OUFCQ0RFRjAxMjM0NTY3ODlBQkNERUY=`
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-customer-key")]
    pub customer_key: Option<String>,

    /// 服务端加密密钥的 MD5 哈希值，使用 Base64 编码。
    /// 例如`U5L61r7jcwdNvT7frmUG8g==`。
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-customer-key-md5")]
    pub customer_key_md5: Option<String>,
}

/// 上传/复制时的服务端加密方式（三选一）
///
/// `CosOptions` 不能 derive 到 enum，因此手写请求选项展开逻辑，
/// 在 [`ObjectPutOptions::sse`] 上通过 `#[cos(flatten)]` 使用。
#[derive(Debug, Clone)]
pub enum SseHeaderOptions {
    /// SSE-COS
    Cos(SseCosHeaderOptions),
    /// SSE-KMS
    Kms(SseKmsHeaderOptions),
    /// SSE-C
    Customer(SseCHeaderOptions),
}

impl RequestOptions for SseHeaderOptions {
    fn apply(&self, parts: &mut RequestParts) -> CosResult<()> {
        match self {
            Self::Cos(opt) => opt.apply(parts),
            Self::Kms(opt) => opt.apply(parts),
            Self::Customer(opt) => opt.apply(parts),
        }
    }
}

/// PUT Object 请求选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectPutOptions {
    /// RFC 2616中定义的缓存指令，将作为对象元数据保存。
    #[builder(into)]
    #[cos(header = "cache-control")]
    pub cache_control: Option<String>,

    /// RFC 2616中定义的文件名称，将作为对象元数据保存。例如：
    /// * `inline`：直接预览文件内容。
    /// * `attachment`：以原文件名的形式下载到浏览器指定路径。
    /// * `attachment; filename="FileName"`：以自定义文件名的形式下载到浏览器指定路径。FileName 用于自定义下载后的文件名称，例如 `example.jpg`。
    #[builder(into)]
    #[cos(header = "content-disposition")]
    pub content_disposition: Option<String>,

    /// RFC 2616中定义的编码格式，将作为对象元数据保存。
    #[builder(into)]
    #[cos(header = "content-encoding")]
    pub content_encoding: Option<String>,

    /// RFC 2616中定义的 HTTP 请求内容类型（MIME），此头部用于描述待上传对象的内容类型，将作为对象元数据保存。
    /// 例如：`application/xml` 或 `image/jpeg`。
    #[builder(into)]
    #[cos(header = "content-type")]
    pub content_type: Option<String>,

    /// RFC 2616中定义的缓存失效时间，是绝对日期和时间，将作为对象元数据保存。
    #[builder(into)]
    #[cos(header = "expires")]
    pub expires: Option<String>,

    /// RFC 2616中定义的传输编码格式，如果希望在上传时分块传输，则指定 `Transfer-Encoding: chunked` 请求头部，不能指定 `Content-Length` 请求头部。
    #[builder(into)]
    #[cos(header = "transfer-encoding")]
    pub transfer_encoding: Option<String>,

    /// RFC 1864中定义的请求体内容的16字节（128位）二进制 MD5 哈希值的 Base64 编码形式，用于完整性检查，验证请求体在传输过程中是否发生变化，
    /// 最终的取值长度应为24个字符，请注意在编写代码时使用正确的方法和参数，例如 `ZzD3iDJdrMAAb00lgLLeig==`。
    #[builder(into)]
    #[cos(header = "content-md5")]
    pub content_md5: Option<String>,

    /// ACL 权限设置
    #[builder(into)]
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 自定义元数据：每个键值对写入 `x-cos-meta-{key}` 请求头。
    #[cos(header_prefix = "x-cos-meta-")]
    pub metadata: Option<BTreeMap<String, String>>,

    /// 对象存储类型，默认值为 `STANDARD`。参考值有：
    /// * `STANDARD`：标准存储
    /// * `STANDARD_IA`：低频存储
    /// * `ARCHIVE`：归档存储
    /// * `DEEP_ARCHIVE`：深度归档存储
    /// * `MAZ_STANDARD`：标准存储（多 AZ）
    /// * `MAZ_STANDARD_IA`：低频存储（多 AZ）
    /// * `MAZ_ARCHIVE`：归档存储（多 AZ）
    /// * `INTELLIGENT_TIERING`：智能分层存储
    /// * `MAZ_INTELLIGENT_TIERING`：智能分层存储（多 AZ）
    #[builder(into)]
    #[cos(header = "x-cos-storage-class")]
    pub storage_class: Option<String>,

    /// 针对本次上传进行流量控制的限速值，必须为数字，单位默认为 bit/s。限速值设置范围为819200 - 838860800，
    /// 即800Kb/s - 800Mb/s，如果超出该范围将返回400错误。
    #[cos(header = "x-cos-traffic-limit")]
    pub traffic_limit: Option<u32>,

    /// 对象的标签集合，最多可设置10个标签（例如，`Key1=Value1 & Key2=Value2`）。标签集合中的 Key 和 Value 必须先进行 URL 编码。
    #[builder(into)]
    #[cos(header = "x-cos-tagging")]
    pub tagging: Option<String>,

    /// 针对未开启版本控制的存储桶，上传文件时，用于指定上传操作时是否禁止覆盖同名对象：
    /// * 不携带 x-cos-forbid-overwrite 头部或指定为 false 时，默认覆盖同名 Object。
    /// * 指定 x-cos-forbid-overwrite 为 true 时，表示禁止覆盖同名 Object。
    #[builder(into)]
    #[cos(header = "x-cos-forbid-overwrite")]
    pub forbid_overwrite: Option<bool>,

    /// 服务端加密方式（SSE-COS / SSE-KMS / SSE-C 三选一）
    #[builder(into)]
    #[cos(flatten)]
    pub sse: Option<SseHeaderOptions>,

    /// ReturnBody 模板的 Base64 编码（可用 [`encode_return_body`](crate::object::encode_return_body) 生成）
    ///
    /// 携带后响应体为 JSON（或 HTTP 203 时的错误信息）。
    /// 官方文档：<https://cloud.tencent.com/document/product/436/97529>
    #[builder(into)]
    #[cos(header = "x-cos-return-body")]
    pub return_body: Option<String>,
}

/// PUT Object 响应
///
/// 无 ReturnBody 时响应体通常为空；携带 ReturnBody 时见
/// [`return_body`](Self::return_body)。
#[derive(Debug, Clone, Default, FromResponseHeaders)]
pub struct ObjectPutResponse {
    /// SSE 加密类型（自动识别），无加密时为 `None`
    #[cos(skip)]
    pub sse: Option<SseRespHeaderEnum>,

    /// ReturnBody 解析结果；未携带 `x-cos-return-body` 或响应体为空时为 `None`
    #[cos(skip)]
    pub return_body: Option<super::ReturnBodyOutcome>,
}

impl FromHttpResponse for ObjectPutResponse {
    fn from_http(status: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data = Self::from_headers(headers)?;
        data.sse = detect_sse(headers)?;
        data.return_body = super::parse_put_post_return_body(status, &body)?;
        Ok(data)
    }
}

/// HEAD Object 请求选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectHeadOptions {
    /// 当启用版本控制时，指定要查询的版本 ID，如不指定则查询对象的最新版本
    #[builder(into)]
    #[cos(query = "versionId")]
    pub version_id: Option<String>,

    /// 当对象在指定时间后被修改，则返回 HTTP 状态码为200（OK），否则返回 HTTP 状态码为304（Not Modified）
    #[builder(into)]
    #[cos(header = "if-modified-since")]
    pub if_modified_since: Option<String>,

    /// 当对象在指定时间后未被修改，则返回 HTTP 状态码为200（OK），否则返回 HTTP 状态码为412（Precondition Failed）
    #[builder(into)]
    #[cos(header = "if-unmodified-since")]
    pub if_unmodified_since: Option<String>,

    /// 当对象的 ETag 与指定的值一致，则返回 HTTP 状态码为200（OK），否则返回 HTTP 状态码为412（Precondition Failed）
    #[builder(into)]
    #[cos(header = "if-match")]
    pub if_match: Option<String>,

    /// 当对象的 ETag 与指定的值不一致，则返回 HTTP 状态码为200（OK），否则返回 HTTP 状态码为304（Not Modified）
    #[builder(into)]
    #[cos(header = "if-none-match")]
    pub if_none_match: Option<String>,
}

/// HEAD Object 响应
///
/// 通用头部（`content-length`、`etag`、`crc64`、`request_id` 等）已统一放在
/// [`CosResponse::headers`](crate::CosResponse::headers) 中，此结构体仅包含
/// Object 特有的响应头。
#[derive(Debug, Clone, Default, FromResponseHeaders)]
pub struct ObjectHeadResponse {
    /// RFC 2616 中定义的缓存指令，仅当对象元数据包含此项时才会返回该头部
    #[cos(header = "cache-control")]
    pub cache_control: Option<String>,

    /// RFC 2616 中定义的文件名称，仅当对象元数据包含此项时才会返回该头部
    #[cos(header = "content-disposition")]
    pub content_disposition: Option<String>,

    /// RFC 2616 中定义的编码格式，仅当对象元数据包含此项时才会返回该头部
    #[cos(header = "content-encoding")]
    pub content_encoding: Option<String>,

    /// RFC 2616 中定义的缓存失效时间，仅当对象元数据包含此项时才会返回该头部
    #[cos(header = "expires")]
    pub expires: Option<String>,

    /// 包括用户自定义元数据头部后缀和用户自定义元数据信息
    #[cos(header_prefix = "x-cos-meta-")]
    pub metadata: Option<BTreeMap<String, String>>,

    /// 对象存储类型，枚举值请参见 存储类型 文档，例如 MAZ_STANDARD，MAZ_STANDARD_IA，
    /// INTELLIGENT_TIERING，MAZ_INTELLIGENT_TIERING，STANDARD_IA，ARCHIVE，
    /// DEEP_ARCHIVE。仅当对象不是标准存储（STANDARD）时才会返回该头部
    #[cos(header = "x-cos-storage-class")]
    pub storage_class: Option<String>,

    /// 当对象的存储类型为智能分层存储时，该头部表示对象所处的存储层，有效值：
    /// * FREQUENT
    /// * INFREQUENT
    /// * ARCHIVE_ACCESS
    /// * DEEP_ARCHIVE_ACCESS
    #[cos(header = "x-cos-storage-tier")]
    pub storage_tier: Option<String>,

    /// 指示当前恢复操作的状态：
    /// * 当恢复操作正在进行中时，该响应头部的值为`ongoing-request="true"`
    /// * 当对象已经恢复时，该响应头部包含 COS 即将删除临时副本的时间，例如`ongoing-request="false", expiry-date="Tue, 19 Nov 2019 16:00:00 GMT"`
    #[cos(header = "x-cos-restore")]
    pub restore: Option<String>,

    /// 当恢复操作正在进行中时返回该响应头部，指示当前的恢复模式、恢复操作请求时间和恢复预期完成时间，
    /// 例如`tier="standard"; request-date="Mon, 18 Nov 2019 09:34:50 GMT";expect-restore-date="Fri, 27 Dec 2019 08:20:00 GMT"`，
    /// 有关恢复模式请参见 [POST Object restore](https://cloud.tencent.com/document/product/436/12633#.E8.AF.B7.E6.B1.82)
    ///
    /// > 说明：仅归档类型对象支持展示恢复预期完成时间，深度归档对象不支持展示恢复预期完成时间。
    #[cos(header = "x-cos-restore-status")]
    pub restore_status: Option<String>,

    /// 对象的版本 ID，仅当对象是版本化存储桶时才会返回该头部
    #[cos(header = "x-cos-version-id")]
    pub version_id: Option<String>,

    /// SSE 加密类型（自动识别），无加密时为 `None`
    #[cos(skip)]
    pub sse: Option<SseRespHeaderEnum>,
}

impl FromHttpResponse for ObjectHeadResponse {
    fn from_http(_: u16, headers: &HeaderMap, _: Bytes) -> CosResult<Self> {
        let mut data = Self::from_headers(headers)?;
        data.sse = detect_sse(headers)?;
        Ok(data)
    }
}

/// DELETE Object 响应
#[derive(Debug, Clone, Default, FromResponseHeaders, FromHttpResponse)]
#[cos(from_http = "headers")]
pub struct ObjectDeleteResponse {
    /// 对象的版本 ID 或删除标记的版本 ID
    #[cos(header = "x-cos-version-id")]
    pub version_id: Option<String>,

    /// * 当使用 versionId 请求参数指定删除标记的版本 ID 时，将返回此响应头部且值为 true，代表删除的版本 ID 对应的是一个删除标记
    /// * 当未使用 versionId 请求参数，且指定对象所在的存储桶启用了版本控制时，将返回此响应头部且值为 true，代表该删除请求创建了一个删除标记作为对象的最新版本
    #[cos(header = "x-cos-delete-marker")]
    pub delete_marker: Option<bool>,
}

/// 批量删除中的单个对象标识
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8289>
#[derive(Debug, Clone, Builder, serde::Serialize)]
pub struct DeleteObjectIdentifier {
    /// 要删除的对象键（无需以 `/` 开头）
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,

    /// 版本 ID。启用版本控制且要删除指定版本时填写；未开启版本控制或需插入删除标记时无需指定
    #[builder(into)]
    #[serde(rename = "VersionId", skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
}

impl From<String> for DeleteObjectIdentifier {
    fn from(key: String) -> Self {
        Self {
            key,
            version_id: None,
        }
    }
}

impl From<&str> for DeleteObjectIdentifier {
    fn from(key: &str) -> Self {
        Self {
            key: key.to_string(),
            version_id: None,
        }
    }
}

/// DELETE Multiple Objects 请求体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8289>
///
/// 单次请求最多删除 1000 个对象。
#[derive(Debug, Clone, Builder, serde::Serialize)]
#[serde(rename = "Delete")]
pub struct DeleteMultipleObjectsRequest {
    /// Quiet 模式：`true` 时响应仅包含删除失败的对象；`false`（默认）为 Verbose 模式，包含每个对象的删除结果
    #[builder(default)]
    #[serde(rename = "Quiet")]
    pub quiet: bool,

    /// 要删除的对象列表（最多 1000 个）
    #[serde(rename = "Object")]
    pub objects: Vec<DeleteObjectIdentifier>,
}

/// DELETE Multiple Objects 响应体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8289>
#[derive(Debug, Clone, Default, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "DeleteResult")]
pub struct DeleteMultipleObjectsResult {
    /// 删除成功的对象条目（Quiet 模式下不返回）
    #[serde(rename = "Deleted", default)]
    pub deleted: Vec<DeletedObject>,

    /// 删除失败的对象条目
    #[serde(rename = "Error", default)]
    pub errors: Vec<DeleteObjectError>,
}

/// 批量删除中删除成功的对象条目
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DeletedObject {
    /// 删除成功的对象键
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 仅当对该对象的删除创建了一个删除标记，或删除的是该对象的一个删除标记时才返回，固定为 `true`
    #[serde(rename = "DeleteMarker", default)]
    pub delete_marker: Option<bool>,

    /// 创建或删除的删除标记的版本 ID
    #[serde(rename = "DeleteMarkerVersionId", default)]
    pub delete_marker_version_id: Option<String>,

    /// 删除成功的版本 ID（仅当请求中指定了要删除对象的版本 ID 时返回）
    #[serde(rename = "VersionId", default)]
    pub version_id: Option<String>,
}

/// 批量删除中删除失败的对象条目
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct DeleteObjectError {
    /// 删除失败的对象键
    #[serde(rename = "Key", default)]
    pub key: String,

    /// 删除失败的版本 ID（仅当请求中指定了版本 ID 时返回）
    #[serde(rename = "VersionId", default)]
    pub version_id: Option<String>,

    /// 删除失败的错误码
    #[serde(rename = "Code", default)]
    pub code: String,

    /// 删除失败的具体错误信息
    #[serde(rename = "Message", default)]
    pub message: String,
}

/// POST Object restore 请求体
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/12633>
///
/// 对归档存储 / 深度归档存储对象发起恢复（解冻），或恢复智能分层归档层 / 深度归档层对象。
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
#[serde(rename = "RestoreRequest")]
pub struct RestoreObjectRequest {
    /// 临时副本有效天数，取值 1–365。
    ///
    /// 归档存储 / 深度归档存储对象必填；智能分层归档层或深度归档层对象不需要指定。
    #[serde(rename = "Days", skip_serializing_if = "Option::is_none")]
    pub days: Option<u32>,

    /// 恢复工作参数（取回模式等）
    #[serde(rename = "CASJobParameters", skip_serializing_if = "Option::is_none")]
    pub cas_job_parameters: Option<CasJobParameters>,
}

/// 恢复工作参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/12633>
#[derive(Debug, Clone, Default, Builder, serde::Serialize)]
pub struct CasJobParameters {
    /// 恢复模式。不指定时默认 `Standard`。
    ///
    /// 归档存储 / 智能分层归档层：
    /// * `Expedited`：快速取回（约 1–5 分钟）
    /// * `Standard`：标准取回（约 3–5 小时）
    /// * `Bulk`：批量取回（约 5–12 小时）
    ///
    /// 深度归档存储 / 智能分层深度归档层：
    /// * `Standard`：标准取回（约 12–24 小时）
    /// * `Bulk`：批量取回（约 24–48 小时）
    #[builder(into)]
    #[serde(rename = "Tier", skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
}

/// OPTIONS Object（CORS 预检）请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8288>
#[derive(Debug, Clone, Builder, CosOptions)]
pub struct OptionsObjectOptions {
    /// 发起 CORS 请求的来源域名
    #[builder(into)]
    #[cos(header = "origin")]
    pub origin: String,

    /// 发起 CORS 请求所用的 HTTP 方法
    #[builder(into)]
    #[cos(header = "access-control-request-method")]
    pub access_control_request_method: String,

    /// 发起 CORS 请求时使用的 HTTP 请求头部，不区分英文大小写，
    /// 可使用英文逗号(,)分隔多个头部
    #[builder(into)]
    #[cos(header = "access-control-request-headers")]
    pub access_control_request_headers: Option<String>,
}

/// OPTIONS Object（CORS 预检）响应
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/8288>
#[derive(Debug, Clone, Default, FromResponseHeaders, FromHttpResponse)]
#[cos(from_http = "headers")]
pub struct OptionsObjectResponse {
    /// 允许发起 CORS 的域名，可能为 `*` 或请求头 Origin 中指定的域名
    #[cos(header = "access-control-allow-origin")]
    pub access_control_allow_origin: Option<String>,

    /// 允许发起 CORS 请求所使用的方法，可使用英文逗号(,)分隔多个方法
    #[cos(header = "access-control-allow-methods")]
    pub access_control_allow_methods: Option<String>,

    /// 允许浏览器获取的 CORS 请求中的 HTTP 响应头部，
    /// 不区分英文大小写，可使用英文逗号(,)分隔多个头部
    #[cos(header = "access-control-expose-headers")]
    pub access_control_expose_headers: Option<String>,

    /// CORS 配置有效时间（秒），在有效期内浏览器无须为同一请求再次发起预检请求
    #[cos(header = "access-control-max-age")]
    pub access_control_max_age: Option<u64>,

    /// 允许发起 CORS 请求时使用的 HTTP 请求头部，
    /// 不区分英文大小写，可使用英文逗号(,)分隔多个头部
    #[cos(header = "access-control-allow-headers")]
    pub access_control_allow_headers: Option<String>,
}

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

/// POST Object 请求选项
///
/// 通过 HTML 表单（multipart/form-data）上传对象。
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/14690>
///
/// 注意：POST Object 不使用 COS 统一的 Authorization 请求签名，而是通过
/// 表单中的 policy / q-sign-algorithm / q-ak / q-key-time / q-signature 字段
/// 完成鉴权，SDK 会自动处理签名计算。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct PostObjectOptions {
    /// RFC 2616 缓存指令，作为对象元数据保存
    #[builder(into)]
    #[cos(form = "Cache-Control")]
    pub cache_control: Option<String>,

    /// RFC 2616 文件名称，作为对象元数据保存
    #[builder(into)]
    #[cos(form = "Content-Disposition")]
    pub content_disposition: Option<String>,

    /// RFC 2616 编码格式，作为对象元数据保存
    #[builder(into)]
    #[cos(form = "Content-Encoding")]
    pub content_encoding: Option<String>,

    /// RFC 2616 内容类型（MIME），作为对象元数据保存。
    /// 注意：浏览器自动携带的 MIME 类型不会被 COS 使用，需显式指定。
    #[builder(into)]
    #[cos(form = "Content-Type")]
    pub content_type: Option<String>,

    /// RFC 2616 缓存失效时间，作为对象元数据保存
    #[builder(into)]
    #[cos(form = "Expires")]
    pub expires: Option<String>,

    /// 上传成功时重定向的目标 URL 地址，如果设置，那么在上传成功时将返回 HTTP 状态码为303（Redirect）及 Location 响应头部，
    /// Location 响应头部的值为该字段指定的 URL 地址，并附加 bucket、key 和 etag 参数
    #[builder(into)]
    #[cos(form = "success_action_redirect")]
    pub success_action_redirect: Option<String>,

    /// 上传成功时返回的 HTTP 状态码：
    /// * `200` — 返回 200 + 空响应体
    /// * `201` — 返回 201 + XML 响应体（PostResponse）
    /// * `204`（默认）— 返回 204 + 空响应体
    ///
    /// > 注意：如果指定了 `success_action_redirect` 字段，则此字段会被忽略。
    #[builder(into)]
    #[cos(form = "success_action_status")]
    pub success_action_status: Option<String>,

    /// 自定义元数据键值对，将作为 `x-cos-meta-{key}` 表单字段
    ///
    /// > **注意：**
    /// > * 用户自定义元数据头部固定格式为 `x-cos-meta-[自定义后缀]`，其中自定义后缀支持减号（-）、数字、英文（a～z）。
    /// > 英文字符的大写字母会被转成小写字母，不支持下划线（_）在内的其他字符。
    /// > * 用户自定义元数据头部没有数量限制，单条大小限制2KB，所有 `x-cos-meta-[自定义后缀]` 头部的总大小不超过4KB。
    #[cos(form_prefix = "x-cos-meta-")]
    pub metadata: Option<BTreeMap<String, String>>,

    /// 对象存储类型。枚举值请参见 [存储类型](https://cloud.tencent.com/document/product/436/33417) 文档，
    /// 例如：`MAZ_STANDARD`、`MAZ_STANDARD_IA`、`INTELLIGENT_TIERING`、`MAZ_INTELLIGENT_TIERING`、
    /// `STANDARD_IA`、`ARCHIVE`、`DEEP_ARCHIVE`
    ///
    /// 默认值：如果是单 AZ 存储桶，则默认为 `STANDARD`；如果是多 AZ 存储桶，则默认为 `MAZ_STANDARD`
    #[builder(into)]
    #[cos(form = "x-cos-storage-class")]
    pub storage_class: Option<String>,

    /// 针对本次上传进行流量控制的限速值，必须为数字，单位默认为 bit/s。限速值设置范围为819200 - 838860800，
    /// 即800Kb/s-800Mb/s，如果超出该范围将返回400错误
    #[cos(form = "x-cos-traffic-limit")]
    pub traffic_limit: Option<u32>,

    /// **针对未开启版本控制的存储桶**，上传文件时，用于指定上传操作时是否禁止覆盖同名对象：
    /// * 不指定 `x-cos-forbid-overwrite` 或指定为 `false` 时，默认覆盖同名 Object
    /// * 指定 `x-cos-forbid-overwrite` 为 `true` 时，表示禁止覆盖同名 Object
    ///
    /// > 注意：当存储桶的版本控制是开启状态时，`x-cos-forbid-overwrite` 设置无效，即允许覆盖同名对象。
    #[builder(into)]
    #[cos(form = "x-cos-forbid-overwrite")]
    pub forbid_overwrite: Option<bool>,

    /// 经过 Base64编码的文件内容 MD5哈希值，用于完整性检查，验证文件内容在传输过程中是否发生变化
    #[builder(into)]
    #[cos(form = "Content-MD5")]
    pub content_md5: Option<String>,

    /// 定义对象的访问控制列表（ACL）属性。枚举值请参见 ACL 概述 文档中对象的预设 ACL 部分，
    /// 例如 `default`，`private`，`public-read` 等，默认为 `default`
    ///
    /// > 注意：如果您不需要进行对象 ACL 控制，请设置为 default 或者此项不进行设置，默认继承存储桶权限。
    #[builder(into)]
    #[cos(form = "acl")]
    pub acl: Option<String>,

    /// 赋予被授权者读取对象的权限，格式为 id="\[OwnerUin\]"，例如 id="100000000001"，
    /// 可使用半角逗号（,）分隔多组被授权者，例如 `id="100000000001",id="100000000002"`
    #[builder(into)]
    #[cos(form = "x-cos-grant-read")]
    pub grant_read: Option<String>,

    /// 赋予被授权者读取对象的访问控制列表（ACL）的权限，格式为 id="\[OwnerUin\]"，例如 id="100000000001"，
    /// 可使用半角逗号（,）分隔多组被授权者，例如 `id="100000000001",id="100000000002"`
    #[builder(into)]
    #[cos(form = "x-cos-grant-read-acp")]
    pub grant_read_acp: Option<String>,

    /// 赋予被授权者写入对象的访问控制列表（ACL）的权限，格式为 id="\[OwnerUin\]"，例如 id="100000000001"，
    /// 可使用半角逗号（,）分隔多组被授权者，例如 `id="100000000001",id="100000000002"`
    #[builder(into)]
    #[cos(form = "x-cos-grant-write-acp")]
    pub grant_write_acp: Option<String>,

    /// 赋予被授权者操作对象的所有权限，格式为 id="\[OwnerUin\]"，例如 id="100000000001"，
    /// 可使用半角逗号（,）分隔多组被授权者，例如 `id="100000000001",id="100000000002"`
    #[builder(into)]
    #[cos(form = "x-cos-grant-full-control")]
    pub grant_full_control: Option<String>,

    /// 服务端加密算法，支持 AES256、cos/kms
    ///
    /// 使用 SSE-COS 或 SSE-KMS 时，此字段为必选项
    #[builder(into)]
    #[cos(form = "x-cos-server-side-encryption")]
    pub sse: Option<String>,

    /// 服务端加密算法，支持 AES256
    ///
    /// 使用 SSE-C 时，此字段为必选项
    #[builder(into)]
    #[cos(form = "x-cos-server-side-encryption-customer-algorithm")]
    pub sse_customer_algorithm: Option<String>,

    /// 当 x-cos-server-side-encryption 值为 cos/kms 时，用于指定加密上下文，
    /// 值为 JSON 格式加密上下文键值对的 Base64编码
    /// 例如 `eyJhIjoiYXNkZmEiLCJiIjoiMTIzMzIxIn0=`
    #[builder(into)]
    #[cos(form = "x-cos-server-side-encryption-context")]
    pub sse_context: Option<String>,

    /// 服务端加密密钥的 Base64编码
    /// 例如 `MDEyMzQ1Njc4OUFCQ0RFRjAxMjM0NTY3ODlBQkNERUY=`
    #[builder(into)]
    #[cos(form = "x-cos-server-side-encryption-customer-key")]
    pub sse_customer_key: Option<String>,

    /// 服务端加密密钥的 MD5哈希值，使用 Base64编码
    /// 例如 `U5L61r7jcwdNvT7frmUG8g==`
    #[builder(into)]
    #[cos(form = "x-cos-server-side-encryption-customer-key-MD5")]
    pub sse_customer_key_md5: Option<String>,

    /// ReturnBody 模板的 Base64 编码（可用 [`encode_return_body`](crate::object::encode_return_body) 生成）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/97529>
    #[builder(into)]
    #[cos(form = "x-cos-return-body")]
    pub return_body: Option<String>,
}

/// POST Object 响应头部
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/14690>
#[derive(Debug, Clone, Default, FromResponseHeaders)]
pub struct PostObjectResponse {
    /// * 当使用 success_action_redirect 表单字段时，此响应头部的值为 success_action_redirect 指定的 URL 地址，
    ///   并附加 bucket、key 和 etag 参数
    /// * 当未使用 success_action_redirect 表单字段时，此响应头部的值为完整的对象访问 URL 地址。
    #[cos(header = "location")]
    pub location: Option<String>,

    /// 对象的版本 ID（在启用版本控制的存储桶中上传对象时返回）
    #[cos(header = "x-cos-version-id")]
    pub version_id: Option<String>,

    /// SSE 加密类型（自动识别），无加密时为 `None`
    #[cos(skip)]
    pub sse: Option<SseRespHeaderEnum>,

    /// ReturnBody 解析结果；未携带时为 `None`
    #[cos(skip)]
    pub return_body: Option<super::ReturnBodyOutcome>,
}

impl FromHttpResponse for PostObjectResponse {
    fn from_http(status: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data = Self::from_headers(headers)?;
        data.sse = detect_sse(headers)?;
        data.return_body = super::parse_put_post_return_body(status, &body)?;
        Ok(data)
    }
}

/// 预设用户组：所有用户（含匿名）
///
/// 用于 [`Grantee::group`] 的 `URI`。
pub const ACL_GROUP_ALL_USERS: &str = "http://cam.qcloud.com/groups/global/AllUsers";

/// 预设用户组：已认证用户
///
/// 用于 [`Grantee::group`] 的 `URI`。
pub const ACL_GROUP_AUTHENTICATED_USERS: &str =
    "http://cam.qcloud.com/groups/global/AuthenticatedUsers";

/// ACL 策略（Object / Bucket ACL 共用 XML 体）
///
/// 官方文档：
/// - GET Object：<https://cloud.tencent.com/document/product/436/7744>
/// - PUT Object：<https://cloud.tencent.com/document/product/436/7748>
/// - GET Bucket：<https://cloud.tencent.com/document/product/436/7733>
/// - PUT Bucket：<https://cloud.tencent.com/document/product/436/7737>
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "AccessControlPolicy")]
pub struct AccessControlPolicy {
    /// 持有者信息
    #[serde(rename = "Owner", default)]
    pub owner: Owner,

    /// 授权列表
    #[serde(rename = "AccessControlList", default)]
    pub access_control_list: AccessControlList,
}

/// 授权列表容器
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccessControlList {
    /// 单条授权（最多 100 条）
    #[serde(rename = "Grant", default)]
    pub grants: Vec<Grant>,
}

/// 单条 ACL 授权
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Grant {
    /// 被授权者
    #[serde(rename = "Grantee")]
    pub grantee: Grantee,

    /// 权限，例如 `READ`、`WRITE`、`READ_ACP`、`WRITE_ACP`、`FULL_CONTROL`
    #[builder(into)]
    #[serde(rename = "Permission")]
    pub permission: String,
}

/// 被授权者（`xsi:type` 为 `Group` 或 `CanonicalUser`）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Grantee {
    /// XML 命名空间，序列化时一般为
    /// `http://www.w3.org/2001/XMLSchema-instance`
    #[builder(into)]
    #[serde(
        rename = "@xmlns:xsi",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xmlns_xsi: Option<String>,

    /// `Group` 或 `CanonicalUser`
    ///
    /// 反序列化时 quick-xml 使用属性 local name（`@type`）；
    /// 序列化时写出 `xsi:type` 以符合 COS 请求格式。
    #[builder(into)]
    #[serde(
        rename = "@xsi:type",
        alias = "@type",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub xsi_type: Option<String>,

    /// 预设用户组 URI（`xsi:type = Group` 时使用）
    #[builder(into)]
    #[serde(rename = "URI", default, skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,

    /// 被授权者完整 ID（`xsi:type = CanonicalUser` 时使用）
    #[builder(into)]
    #[serde(rename = "ID", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// 被授权者显示名（响应中常见；请求时可选）
    #[builder(into)]
    #[serde(
        rename = "DisplayName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// 显示名称
    pub display_name: Option<String>,
}

impl Grantee {
    /// 构造预设用户组被授权者（`xsi:type = Group`）
    pub fn group(uri: impl Into<String>) -> Self {
        Self {
            xmlns_xsi: Some("http://www.w3.org/2001/XMLSchema-instance".into()),
            xsi_type: Some("Group".into()),
            uri: Some(uri.into()),
            id: None,
            display_name: None,
        }
    }

    /// 构造主账号 / 用户被授权者（`xsi:type = CanonicalUser`）
    pub fn canonical_user(id: impl Into<String>, display_name: Option<String>) -> Self {
        Self {
            xmlns_xsi: Some("http://www.w3.org/2001/XMLSchema-instance".into()),
            xsi_type: Some("CanonicalUser".into()),
            uri: None,
            id: Some(id.into()),
            display_name,
        }
    }
}

/// PUT Object ACL 请求选项
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/7748>
///
/// 通过请求头（[`acl`](Self::acl)）或请求体（[`access_control_policy`](Self::access_control_policy)）
/// 设置 ACL，**二者只能选其一**。
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectPutAclOptions {
    /// 通过 `x-cos-acl` / `x-cos-grant-*` 请求头设置 ACL
    #[cos(flatten)]
    pub acl: Option<AclHeaderOptions>,

    /// 通过 XML 请求体设置完整 ACL 策略
    #[cos(body = "xml")]
    pub access_control_policy: Option<AccessControlPolicy>,
}

/// 标签集合 XML 体（Object / Bucket tagging 共用）
///
/// 官方文档：
/// - Object PUT：<https://cloud.tencent.com/document/product/436/42997>
/// - Object GET：<https://cloud.tencent.com/document/product/436/42998>
/// - Bucket PUT：<https://cloud.tencent.com/document/product/436/34838>
/// - Bucket GET：<https://cloud.tencent.com/document/product/436/34837>
///
/// 对象最多 10 个标签，存储桶最多 50 个；PUT 为覆盖写。
#[derive(
    Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize, FromHttpResponse,
)]
#[cos(from_http = "xml")]
#[serde(rename = "Tagging")]
pub struct Tagging {
    /// 标签集合
    #[serde(rename = "TagSet", default)]
    pub tag_set: TagSet,
}

impl Tagging {
    /// 由标签列表构造
    pub fn from_tags(tags: impl IntoIterator<Item = Tag>) -> Self {
        Self {
            tag_set: TagSet {
                tags: tags.into_iter().collect(),
            },
        }
    }
}

/// 标签集合容器
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TagSet {
    /// 标签列表（对象最多 10 个，存储桶最多 50 个）
    #[serde(rename = "Tag", default)]
    pub tags: Vec<Tag>,
}

/// 单个标签（键值对）
#[derive(Debug, Clone, Default, Builder, serde::Serialize, serde::Deserialize)]
pub struct Tag {
    /// 标签键，不可为空，长度小于 128 字节
    #[builder(into)]
    #[serde(rename = "Key")]
    pub key: String,

    /// 标签值，长度小于 256 字节
    #[builder(into)]
    #[serde(rename = "Value")]
    pub value: String,
}

impl Tag {
    /// 构造标签
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CosResult;

    #[test]
    fn test_sse_enum_cos_applies_headers() -> CosResult<()> {
        let opt = ObjectPutOptions::builder()
            .sse(SseHeaderOptions::Cos(
                SseCosHeaderOptions::builder().encryption("AES256").build(),
            ))
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-server-side-encryption"], "AES256");
        assert!(
            !parts
                .headers
                .contains_key("x-cos-server-side-encryption-customer-key")
        );
        Ok(())
    }

    #[test]
    fn test_sse_enum_customer_applies_headers() -> CosResult<()> {
        let opt = ObjectPutOptions::builder()
            .sse(SseHeaderOptions::Customer(
                SseCHeaderOptions::builder()
                    .customer_algorithm("AES256")
                    .customer_key("key")
                    .customer_key_md5("md5")
                    .build(),
            ))
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.headers["x-cos-server-side-encryption-customer-algorithm"],
            "AES256"
        );
        assert_eq!(
            parts.headers["x-cos-server-side-encryption-customer-key"],
            "key"
        );
        Ok(())
    }

    #[test]
    fn test_get_options_only_sse_c() -> CosResult<()> {
        let opt = ObjectGetOptions::builder()
            .sse_c(
                SseCHeaderOptions::builder()
                    .customer_algorithm("AES256")
                    .customer_key("key")
                    .build(),
            )
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(
            parts.headers["x-cos-server-side-encryption-customer-algorithm"],
            "AES256"
        );
        assert!(!parts.headers.contains_key("x-cos-server-side-encryption"));
        Ok(())
    }

    #[test]
    fn test_sse_resp_detect_cos() -> CosResult<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-server-side-encryption", "AES256".parse().unwrap());

        match detect_sse(&headers)? {
            Some(SseRespHeaderEnum::SseCos(h)) => {
                assert_eq!(h.encryption.as_deref(), Some("AES256"));
            }
            other => panic!("expected SseCos, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_sse_resp_detect_kms() -> CosResult<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert("x-cos-server-side-encryption", "cos/kms".parse().unwrap());
        headers.insert(
            "x-cos-server-side-encryption-cos-kms-key-id",
            "key-123".parse().unwrap(),
        );

        match detect_sse(&headers)? {
            Some(SseRespHeaderEnum::SseKms(h)) => {
                assert_eq!(h.encryption.as_deref(), Some("cos/kms"));
                assert_eq!(h.kms_key_id.as_deref(), Some("key-123"));
            }
            other => panic!("expected SseKms, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_sse_resp_detect_customer() -> CosResult<()> {
        let mut headers = http::HeaderMap::new();
        headers.insert(
            "x-cos-server-side-encryption-customer-algorithm",
            "AES256".parse().unwrap(),
        );
        headers.insert(
            "x-cos-server-side-encryption-customer-key-md5",
            "md5hash".parse().unwrap(),
        );

        match detect_sse(&headers)? {
            Some(SseRespHeaderEnum::SseC(h)) => {
                assert_eq!(h.customer_algorithm.as_deref(), Some("AES256"));
                assert_eq!(h.customer_key_md5.as_deref(), Some("md5hash"));
            }
            other => panic!("expected SseC, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_sse_resp_none_when_no_sse_headers() -> CosResult<()> {
        let headers = http::HeaderMap::new();
        assert!(detect_sse(&headers)?.is_none());
        Ok(())
    }

    #[test]
    fn test_delete_multiple_request_xml() -> CosResult<()> {
        let req = DeleteMultipleObjectsRequest::builder()
            .quiet(false)
            .objects(vec![
                DeleteObjectIdentifier::from("example-object-1.jpg"),
                DeleteObjectIdentifier::builder()
                    .key("example-object-2.jpg")
                    .version_id("MTg0NDUxNzc2ODcwMjYyNjIwMTM")
                    .build(),
            ])
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert_eq!(
            xml,
            concat!(
                "<Delete>",
                "<Quiet>false</Quiet>",
                "<Object><Key>example-object-1.jpg</Key></Object>",
                "<Object><Key>example-object-2.jpg</Key>",
                "<VersionId>MTg0NDUxNzc2ODcwMjYyNjIwMTM</VersionId></Object>",
                "</Delete>",
            )
        );
        Ok(())
    }

    #[test]
    fn test_delete_multiple_result_xml() -> CosResult<()> {
        let xml = r#"<DeleteResult>
            <Deleted>
                <Key>example-object-1.jpg</Key>
                <DeleteMarker>true</DeleteMarker>
                <DeleteMarkerVersionId>MTg0NDUxNzc2ODQ2NjU3ODM4NTc</DeleteMarkerVersionId>
            </Deleted>
            <Deleted>
                <Key>example-object-2.jpg</Key>
                <VersionId>MTg0NDUxNzc2ODcwMjYyNjIwMTM</VersionId>
            </Deleted>
            <Error>
                <Key>example-object-4.jpg</Key>
                <VersionId>MTg0NDUxNzc2ODQ2NjQ0NjI0MDQ</VersionId>
                <Code>PathConflict</Code>
                <Message>Path conflict.</Message>
            </Error>
        </DeleteResult>"#;
        let result: DeleteMultipleObjectsResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.deleted.len(), 2);
        assert_eq!(result.deleted[0].key, "example-object-1.jpg");
        assert_eq!(result.deleted[0].delete_marker, Some(true));
        assert_eq!(
            result.deleted[0].delete_marker_version_id.as_deref(),
            Some("MTg0NDUxNzc2ODQ2NjU3ODM4NTc")
        );
        assert_eq!(result.deleted[1].key, "example-object-2.jpg");
        assert_eq!(
            result.deleted[1].version_id.as_deref(),
            Some("MTg0NDUxNzc2ODcwMjYyNjIwMTM")
        );
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0].key, "example-object-4.jpg");
        assert_eq!(result.errors[0].code, "PathConflict");
        assert_eq!(result.errors[0].message, "Path conflict.");
        Ok(())
    }

    #[test]
    fn test_delete_multiple_result_quiet_empty() -> CosResult<()> {
        let result: DeleteMultipleObjectsResult = quick_xml::de::from_str("<DeleteResult/>")?;
        assert!(result.deleted.is_empty());
        assert!(result.errors.is_empty());
        Ok(())
    }

    #[test]
    fn test_restore_request_xml_archive() -> CosResult<()> {
        let req = RestoreObjectRequest::builder()
            .days(1)
            .cas_job_parameters(CasJobParameters::builder().tier("Expedited").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert_eq!(
            xml,
            concat!(
                "<RestoreRequest>",
                "<Days>1</Days>",
                "<CASJobParameters><Tier>Expedited</Tier></CASJobParameters>",
                "</RestoreRequest>",
            )
        );
        Ok(())
    }

    #[test]
    fn test_restore_request_xml_intelligent_tiering() -> CosResult<()> {
        // 智能分层归档层：只需 Tier，不指定 Days
        let req = RestoreObjectRequest::builder()
            .cas_job_parameters(CasJobParameters::builder().tier("Expedited").build())
            .build();
        let xml = quick_xml::se::to_string(&req)?;
        assert_eq!(
            xml,
            concat!(
                "<RestoreRequest>",
                "<CASJobParameters><Tier>Expedited</Tier></CASJobParameters>",
                "</RestoreRequest>",
            )
        );
        Ok(())
    }

    #[test]
    fn test_acl_policy_xml_roundtrip() -> CosResult<()> {
        let xml = concat!(
            r#"<AccessControlPolicy>"#,
            r#"<Owner>"#,
            r#"<ID>qcs::cam::uin/100000000001:uin/100000000001</ID>"#,
            r#"<DisplayName>100000000001</DisplayName>"#,
            r#"</Owner>"#,
            r#"<AccessControlList>"#,
            r#"<Grant>"#,
            r#"<Grantee xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="Group">"#,
            r#"<URI>http://cam.qcloud.com/groups/global/AllUsers</URI>"#,
            r#"</Grantee>"#,
            r#"<Permission>READ</Permission>"#,
            r#"</Grant>"#,
            r#"<Grant>"#,
            r#"<Grantee xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="CanonicalUser">"#,
            r#"<ID>qcs::cam::uin/100000000001:uin/100000000001</ID>"#,
            r#"<DisplayName>100000000001</DisplayName>"#,
            r#"</Grantee>"#,
            r#"<Permission>FULL_CONTROL</Permission>"#,
            r#"</Grant>"#,
            r#"</AccessControlList>"#,
            r#"</AccessControlPolicy>"#,
        );
        let policy: AccessControlPolicy = quick_xml::de::from_str(xml)?;
        assert_eq!(
            policy.owner.id,
            "qcs::cam::uin/100000000001:uin/100000000001"
        );
        assert_eq!(policy.access_control_list.grants.len(), 2);
        assert_eq!(
            policy.access_control_list.grants[0]
                .grantee
                .xsi_type
                .as_deref(),
            Some("Group")
        );
        assert_eq!(
            policy.access_control_list.grants[0].grantee.uri.as_deref(),
            Some(ACL_GROUP_ALL_USERS)
        );
        assert_eq!(policy.access_control_list.grants[0].permission, "READ");
        assert_eq!(
            policy.access_control_list.grants[1]
                .grantee
                .xsi_type
                .as_deref(),
            Some("CanonicalUser")
        );
        assert_eq!(
            policy.access_control_list.grants[1].permission,
            "FULL_CONTROL"
        );

        let encoded = quick_xml::se::to_string(&policy)?;
        let again: AccessControlPolicy = quick_xml::de::from_str(&encoded)?;
        assert_eq!(again.owner.id, policy.owner.id);
        assert_eq!(
            again.access_control_list.grants.len(),
            policy.access_control_list.grants.len()
        );
        Ok(())
    }

    #[test]
    fn test_put_acl_options_headers() -> CosResult<()> {
        let opt = ObjectPutAclOptions::builder()
            .acl(
                AclHeaderOptions::builder()
                    .x_cos_acl("public-read")
                    .x_cos_grant_read_acp(r#"id="100000000002""#)
                    .build(),
            )
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        assert_eq!(parts.headers["x-cos-acl"], "public-read");
        assert_eq!(
            parts.headers["x-cos-grant-read-acp"],
            r#"id="100000000002""#
        );
        assert!(parts.body.is_none());
        Ok(())
    }

    #[test]
    fn test_put_acl_options_body() -> CosResult<()> {
        let policy = AccessControlPolicy {
            owner: Owner {
                id: "qcs::cam::uin/100000000001:uin/100000000001".into(),
                display_name: "100000000001".into(),
            },
            access_control_list: AccessControlList {
                grants: vec![
                    Grant::builder()
                        .grantee(Grantee::group(ACL_GROUP_ALL_USERS))
                        .permission("READ")
                        .build(),
                ],
            },
        };
        let opt = ObjectPutAclOptions::builder()
            .access_control_policy(policy)
            .build();
        let parts = RequestParts::from_options(Some(&opt))?;
        let body = std::str::from_utf8(parts.body.as_deref().unwrap_or_default()).unwrap();
        assert!(body.contains("<AccessControlPolicy>"));
        assert!(body.contains("<Permission>READ</Permission>"));
        assert!(body.contains("xsi:type"));
        assert!(parts.headers.get("x-cos-acl").is_none());
        Ok(())
    }

    #[test]
    fn test_tagging_xml_roundtrip() -> CosResult<()> {
        let xml = concat!(
            "<Tagging>",
            "<TagSet>",
            "<Tag><Key>age</Key><Value>18</Value></Tag>",
            "<Tag><Key>name</Key><Value>xiaoming</Value></Tag>",
            "</TagSet>",
            "</Tagging>",
        );
        let tagging: Tagging = quick_xml::de::from_str(xml)?;
        assert_eq!(tagging.tag_set.tags.len(), 2);
        assert_eq!(tagging.tag_set.tags[0].key, "age");
        assert_eq!(tagging.tag_set.tags[0].value, "18");
        assert_eq!(tagging.tag_set.tags[1].key, "name");
        assert_eq!(tagging.tag_set.tags[1].value, "xiaoming");

        let encoded = quick_xml::se::to_string(&Tagging::from_tags([
            Tag::new("age", "18"),
            Tag::new("name", "xiaoming"),
        ]))?;
        assert_eq!(encoded, xml);
        Ok(())
    }
}
