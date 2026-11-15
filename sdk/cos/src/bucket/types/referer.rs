use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// - GET：<https://cloud.tencent.com/document/product/436/32493>
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "RefererConfiguration")]
pub struct RefererConfiguration {
    /// 是否开启防盗链：`Enabled` / `Disabled`
    #[builder(into)]
    #[serde(rename = "Status")]
    pub status: String,

    /// 防盗链类型：`Black-List` / `White-List`
    #[builder(into)]
    #[serde(rename = "RefererType")]
    pub referer_type: String,

    /// 生效域名列表（前缀匹配，支持通配符 `*`、端口、IP）
    #[serde(rename = "DomainList")]
    pub domain_list: RefererDomainList,

    /// 是否允许空 Referer：`Allow` / `Deny`，默认 `Deny`
    #[builder(into)]
    #[serde(
        rename = "EmptyReferConfiguration",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub empty_refer_configuration: Option<String>,
}

/// 防盗链域名列表
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct RefererDomainList {
    /// 单条生效域名，如 `www.qq.com`、`192.168.1.2:8080`、`*.qq.com`
    #[builder(default)]
    #[serde(rename = "Domain", default)]
    pub domains: Vec<String>,
}
