use std::collections::BTreeMap;

use bon::Builder;
use bytes::Bytes;
use http::HeaderMap;
use tencent_cloud_cos_derive::CosOptions;

use super::{SseHeaderOptions, SseRespHeaderEnum, detect_sse};
#[cfg(feature = "ci")]
use crate::ci::PicOperations;
use crate::{AclHeaderOptions, CosResult, FromHttpResponse, FromResponseHeaders, header_string};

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

    /// 上传时图片处理（`Pic-Operations` JSON）
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/436/115609>
    #[cfg(feature = "ci")]
    #[builder(into)]
    #[cos(header = "pic-operations")]
    pub pic_operations: Option<PicOperations>,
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
    pub return_body: Option<crate::object::ReturnBodyOutcome>,
}

impl FromHttpResponse for ObjectPutResponse {
    fn from_http(status: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data = Self::from_headers(headers)?;
        data.sse = detect_sse(headers)?;
        data.return_body = crate::object::parse_put_post_return_body(
            status,
            header_string(headers, "content-type").as_deref(),
            &body,
        )?;
        Ok(data)
    }
}
