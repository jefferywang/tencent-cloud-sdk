use std::collections::BTreeMap;

use bon::Builder;
use bytes::Bytes;
use http::HeaderMap;
use tencent_cloud_cos_derive::CosOptions;

use super::{SseRespHeaderEnum, detect_sse};
use crate::{CosResult, FromHttpResponse, FromResponseHeaders};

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
    pub return_body: Option<crate::object::ReturnBodyOutcome>,
}

impl FromHttpResponse for PostObjectResponse {
    fn from_http(status: u16, headers: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let mut data = Self::from_headers(headers)?;
        data.sse = detect_sse(headers)?;
        data.return_body = crate::object::parse_put_post_return_body(status, &body)?;
        Ok(data)
    }
}
