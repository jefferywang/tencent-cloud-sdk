//! 云联网相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AttachCcnRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/58798>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct AttachCcnRequest {
    /// 云联网实例ID。可通过[DescribeCcns](https://cloud.tencent.com/document/product/215/19199)接口返回值中的CcnId获取。
    #[builder(into)]
    pub ccn_id: String,
}

/// 云联网关联的实例列表。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct CcnAttachedInstance {
    /// 云联网ID。
    pub ccn_id: Option<String>,
    /// 关联实例CIDR。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub cidr_block: Vec<String>,
    /// 关联实例状态： • PENDING：申请中 • ACTIVE：已连接 • EXPIRED：已过期 • REJECTED：已拒绝 • DELETED：已删除 •
    /// FAILED：失败的（2小时后将异步强制解关联） • ATTACHING：关联中 • DETACHING：解关联中 • DETACHFAILED：解关联失败（2小时后将异步强制解关联）
    pub state: Option<String>,
    /// 关联时间。
    pub attached_time: Option<String>,
    /// 备注
    pub description: Option<String>,
}

/// `DescribeCcnAttachedInstancesRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/58797>
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeCcnAttachedInstancesRequest {}

/// `DescribeCcnAttachedInstancesResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/58797>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeCcnAttachedInstancesResponse {
    /// 云联网关联的实例列表。
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub ccn_attached_instance_set: Vec<CcnAttachedInstance>,
}

/// `DetachCcnRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/58796>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DetachCcnRequest {
    /// 云联网实例ID。可通过[DescribeCcnAttachedInstances](https://cloud.tencent.com/document/product/1207/58797)接口返回值中的CcnId获取。
    #[builder(into)]
    pub ccn_id: String,
}

/// `ResetAttachCcnRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/1207/58795>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct ResetAttachCcnRequest {
    /// 云联网实例ID。可通过[DescribeCcns](https://cloud.tencent.com/document/product/215/19199)接口返回值中的CcnId获取。
    #[builder(into)]
    pub ccn_id: String,
}
