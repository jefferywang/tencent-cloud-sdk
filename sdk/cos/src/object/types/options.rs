use bon::Builder;
use tencent_cloud_cos_derive::CosOptions;

use crate::{FromHttpResponse, FromResponseHeaders};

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
