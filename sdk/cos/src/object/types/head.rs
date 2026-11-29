use std::collections::BTreeMap;

use bon::Builder;
use bytes::Bytes;
use http::HeaderMap;
use tencent_cloud_cos_derive::CosOptions;

use super::{SseCHeaderOptions, SseRespHeaderEnum, detect_sse};
use crate::{CosResult, FromHttpResponse, FromResponseHeaders};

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

    /// SSE-C 对象 HEAD 时需携带与上传时相同的密钥
    #[builder(into)]
    #[cos(flatten)]
    pub sse_c: Option<SseCHeaderOptions>,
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
