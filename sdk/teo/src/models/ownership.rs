//! 归属权相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `VerifyOwnershipRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/98879>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct VerifyOwnershipRequest {
    /// 站点域名或者站点下的加速域名。
    #[builder(into)]
    pub domain: String,
}

/// `VerifyOwnershipResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1552/98879>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct VerifyOwnershipResponse {
    /// 归属权验证结果。 success：验证成功； fail：验证失败。
    pub status: Option<String>,
    /// 当验证结果为不通过时，该字段会返回原因，协助您排查问题。
    pub result: Option<String>,
}
