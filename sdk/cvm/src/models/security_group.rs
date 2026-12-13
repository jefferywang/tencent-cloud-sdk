//! 安全组相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `AssociateSecurityGroupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/31282>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct AssociateSecurityGroupsRequest {
    /// 要绑定的`安全组ID`，类似sg-efil73jd，只支持绑定单个安全组。可通过
    /// [DescribeSecurityGroups](https://cloud.tencent.com/document/product/215/15808)
    /// 接口返回值中的`SecurityGroupId`获取。
    #[builder(into)]
    pub security_group_ids: Vec<String>,
    /// 被绑定的`实例ID`，类似ins-lesecurk，支持指定多个实例，每次请求批量实例的上限为100。可通过
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}

/// `DisassociateSecurityGroupsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/213/31281>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
pub struct DisassociateSecurityGroupsRequest {
    /// 要解绑的`安全组ID`，类似sg-efil73jd，只支持解绑单个安全组。可通过
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口返回值中的`SecurityGroupIds`获取实例绑定的安全组。
    #[builder(into)]
    pub security_group_ids: Vec<String>,
    /// 被解绑的`实例ID`，类似ins-lesecurk，支持指定多个实例，每次请求批量实例的上限为100。可通过
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728) 接口返回值中的`InstanceId`获取。
    #[builder(into)]
    pub instance_ids: Vec<String>,
}
