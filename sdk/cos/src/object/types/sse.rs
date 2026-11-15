use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::{CosResult, FromResponseHeaders, RequestOptions, RequestParts};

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
/// 在 [`ObjectPutOptions::sse`](crate::object::ObjectPutOptions::sse) 上通过 `#[cos(flatten)]` 使用。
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
