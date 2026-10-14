use std::collections::BTreeMap;

use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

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

    /// 服务端加密专用头部
    #[builder(into)]
    #[cos(flatten)]
    pub sse: Option<SseHeaderOptions>,
}

/// ACLHeader 选项
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct AclHeaderOptions {
    /// 定义对象的访问控制列表（ACL）属性。默认为 default。
    /// 可选值：
    /// - `default`: 集成权限
    /// - `private`:私有读写
    /// - `public-read`: 公有读私有写
    #[builder(into)]
    #[cos(header = "x-cos-acl")]
    pub x_cos_acl: Option<String>,

    /// 赋予被授权者读取对象的权限，格式为 `id="[OwnerUin]"`，例如 `id="100000000001"`，
    /// 可使用半角逗号（,）分隔多组被授权者，例如 `id="100000000001",id="100000000002"`。
    #[builder(into)]
    #[cos(header = "x-cos-grant-read")]
    pub x_cos_grant_read: Option<String>,

    #[builder(into)]
    #[cos(header = "x-cos-grant-write")]
    pub x_cos_grant_write: Option<String>,

    /// 赋予被授权者读取对象的访问控制列表（ACL）的权限，格式为 `id="[OwnerUin]"`，例如 `id="100000000001"`，
    /// 可使用半角逗号（,）分隔多组被授权者，例如 `id="100000000001",id="100000000002"`。
    #[builder(into)]
    #[cos(header = "x-cos-grant-read-acp")]
    pub x_cos_grant_read_acp: Option<String>,

    /// 赋予被授权者写入对象的访问控制列表（ACL）的权限，格式为 `id="[OwnerUin]"`，例如 `id="100000000001"`，
    /// 可使用半角逗号（,）分隔多组被授权者，例如 `id="100000000001",id="100000000002"`。
    #[builder(into)]
    #[cos(header = "x-cos-grant-write-acp")]
    pub x_cos_grant_write_acp: Option<String>,

    /// 赋予被授权者操作对象的所有权限，格式为 `id="[OwnerUin]"`，例如 `id="100000000001"`，可使用半角逗号（,）分隔多组被授权者，
    /// 例如 `id="100000000001",id="100000000002"`。
    #[builder(into)]
    #[cos(header = "x-cos-grant-full-control")]
    pub x_cos_grant_full_control: Option<String>,
}

/// 服务端加密专用头部
#[derive(Debug, Clone, Default, Builder, CosOptions)]
pub struct SseHeaderOptions {
    /// 服务端加密算法。
    ///
    /// 使用 SSE-COS 时指定为：AES256 或 SM4。
    /// * `AES256` 代表使用 SSE-COS 模式，加密算法为 AES256。
    /// * `SM4` 代表使用 SSE-COS 模式，加密算法为 SM4。
    ///
    /// 使用 SSE-KMS 时指定为：`cos/kms`。
    ///
    /// > 上传或复制对象（包括简单上传/复制与分块上传/复制）时携带此头部则使用 SSE-COS 加密，不携带此头部会以存储桶加密配置来加密。
    /// > 下载对象时不能指定此头部。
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

    /// 服务端加密专用头部
    #[builder(into)]
    #[cos(flatten)]
    pub sse: Option<SseHeaderOptions>,
}
