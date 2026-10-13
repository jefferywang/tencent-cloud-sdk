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

    /// SSE-C模式加密算法，目前支持 AES256、SM4（新增）
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-customer-algorithm")]
    pub sse_customer_algorithm: Option<String>,

    /// SSE-C: 服务端加密密钥的 Base64 编码
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-customer-key")]
    pub sse_customer_key: Option<String>,

    /// SSE-C: 服务端加密密钥的 MD5 哈希值，使用 Base64 编码
    #[builder(into)]
    #[cos(header = "x-cos-server-side-encryption-customer-key-md5")]
    pub sse_customer_key_md5: Option<String>,
}
