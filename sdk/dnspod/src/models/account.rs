//! 账号信息相关接口 — 请求 / 响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DescribeUserDetailRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56164>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeUserDetailRequest {}

/// `DescribeUserDetailResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1427/56164>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeUserDetailResponse {
    /// 账户信息
    pub user_info: Option<UserInfo>,
}
