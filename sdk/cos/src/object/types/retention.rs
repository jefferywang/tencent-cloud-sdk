//! Object Retention 类型
//!
//! - GET：<https://cloud.tencent.com/document/product/436/55292>
//! - PUT：<https://cloud.tencent.com/document/product/436/95768>

use bon::Builder;
use serde::{Deserialize, Serialize};

use crate::FromHttpResponse;

/// 对象锁定保留配置（PUT / GET Object Retention 请求体与响应体）
#[derive(Debug, Clone, Default, Builder, Serialize, Deserialize, FromHttpResponse)]
#[cos(from_http = "xml")]
#[serde(rename = "Retention")]
pub struct ObjectRetention {
    /// 锁定模式，仅支持 `COMPLIANCE`
    #[builder(into)]
    #[serde(rename = "Mode")]
    pub mode: String,

    /// 保留到期时间（ISO 8601），如 `2022-12-10T08:34:48.000Z`
    #[builder(into)]
    #[serde(rename = "RetainUntilDate")]
    pub retain_until_date: String,
}
