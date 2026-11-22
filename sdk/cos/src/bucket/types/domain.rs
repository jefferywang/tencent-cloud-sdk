//! Bucket Domain（自定义域名）配置类型
//!
//! 官方文档：
//! - PUT：<https://cloud.tencent.com/document/product/436/43882>
//! - GET：<https://cloud.tencent.com/document/product/436/43883>
//! - DELETE：<https://cloud.tencent.com/document/product/436/43885>

use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 存储桶自定义域名配置（`DomainConfiguration`）
///
/// 目前最多 20 条；覆盖写。
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "DomainConfiguration")]
pub struct DomainConfiguration {
    /// 自定义域名规则列表
    #[builder(default)]
    #[serde(rename = "DomainRule", default)]
    pub rules: Vec<DomainRule>,
}

/// 单条自定义域名规则
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize)]
pub struct DomainRule {
    /// 是否上线：`ENABLED` / `DISABLED`
    #[builder(into)]
    #[serde(rename = "Status")]
    pub status: String,

    /// 完整域名，如 `www.example.com`
    #[builder(into)]
    #[serde(rename = "Name")]
    pub name: String,

    /// 源站类型：`REST`（默认）/ `WEBSITE`（静态网站）/ `ACCELERATE`（全球加速）
    #[builder(into)]
    #[serde(rename = "Type")]
    pub domain_type: String,

    /// 强制替换；当前仅支持 `CNAME`（域名已被其他桶绑定且已改 CNAME 指向当前桶时使用）
    #[builder(into)]
    #[serde(
        rename = "ForcedReplacement",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub forced_replacement: Option<String>,
}
