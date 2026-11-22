//! APPEND Object 响应类型
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/7741>

use tencent_cloud_cos_derive::{FromHttpResponse, FromResponseHeaders};

/// APPEND Object 响应（来自响应头）
#[derive(Debug, Clone, Default, FromResponseHeaders, FromHttpResponse)]
#[cos(from_http = "headers")]
pub struct ObjectAppendResponse {
    /// 下一次追加操作的起始点（字节）
    #[cos(header = "x-cos-next-append-position")]
    pub next_append_position: Option<u64>,

    /// 对象 ETag
    #[cos(header = "etag")]
    pub etag: Option<String>,
}
