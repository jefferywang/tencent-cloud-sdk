use std::collections::BTreeMap;

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::{AclHeaderOptions, CosResult, RequestOptions, RequestParts};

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
/// `CosOptions` 不能 derive 到 enum，因此手写 [`RequestOptions`]，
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

#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct ObjectPutOptions {
    /// RFC 2616中定义的 HTTP 请求内容长度（字节）
    /// * 针对 PUT 和 POST 请求（指定 Transfer-Encoding 请求头部的 PUT Object 请求除外），强烈建议携带此头部
    /// * 针对 GET、HEAD、DELETE 和 OPTIONS 请求，不能指定此头部
    #[builder(into)]
    #[cos(header = "content-length")]
    pub(crate) content_length: Option<u64>,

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
}
