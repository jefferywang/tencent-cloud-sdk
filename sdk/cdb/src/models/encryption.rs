//! 数据安全加密相关接口的请求与响应。

use bon::Builder;
use serde::{Deserialize, Serialize};

/// `OpenSSL` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105848>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct OpenSSLRequest {
    /// 实例 ID。只读组 ID 为空时必填。可通过 `DescribeDBInstances` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 只读组 ID。实例 ID 为空时必填。可通过 `DescribeRoGroups` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_id: Option<String>,
}

/// `OpenSSL` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105848>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct OpenSSLResponse {
    /// 异步请求 ID。
    pub async_request_id: Option<String>,
}

/// `DescribeSSLStatus` 请求参数
///
/// 实例 ID 和只读组 ID 两个参数选其一填写即可。单节点（云盘）、云盘版实例不支持开启 SSL，因此不支持查询。
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105849>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeSSLStatusRequest {
    /// 实例 ID。可通过 `DescribeDBInstances` 接口获取。
    ///
    /// 若要查询双节点、三节点实例 SSL 开通情况，请填写实例 ID 参数进行查询。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 只读组 ID。可通过 `DescribeRoGroups` 接口获取。
    ///
    /// 若要查询只读实例或只读组 SSL 开通情况，请填写本参数，并注意填写的都是只读组 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_id: Option<String>,
}

/// `DescribeSSLStatus` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105849>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeSSLStatusResponse {
    /// 是否开通 SSL。`ON` 代表开通，`OFF` 代表未开通。
    pub status: Option<String>,
    /// 证书下载链接。
    pub url: Option<String>,
}

/// `CloseSSL` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105850>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct CloseSSLRequest {
    /// 实例 ID。只读组 ID 为空时必填。可通过 `DescribeDBInstances` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub instance_id: Option<String>,
    /// 只读组 ID。实例 ID 为空时必填。可通过 `DescribeRoGroups` 接口获取。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub ro_group_id: Option<String>,
}

/// `CloseSSL` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/236/105850>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CloseSSLResponse {
    /// 异步请求 ID。
    pub async_request_id: Option<String>,
}
