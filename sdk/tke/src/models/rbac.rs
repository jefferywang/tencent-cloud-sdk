//! 权限管理相关接口 — 请求 / 响应与相关数据类型。

#![allow(clippy::derivable_impls)]

use bon::Builder;
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
use super::common::*;

/// `DeleteUserPermissionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/127541>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DeleteUserPermissionsRequest {
    /// 要授权的用户的唯一标识符（支持子账号 UIN和角色UIN）
    #[builder(into)]
    pub target_uin: String,
    /// 用户最终应拥有的完整权限列表。采用声明式语义，传入的列表代表用户最终应该拥有的全部权限，系统会自动计算差异并执行必要的创建/删除操作。为空或不提供时将清除该用户的所有权限。最大支持 100
    /// 个权限项。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub permissions: Option<Vec<PermissionItem>>,
}

/// `DescribeUserPermissionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/127540>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct DescribeUserPermissionsRequest {
    /// 要查询的用户的唯一标识符（支持子账号 UIN和角色UIN）
    #[builder(into)]
    pub target_uin: String,
}

/// `DescribeUserPermissionsResponse` 返回参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/127540>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct DescribeUserPermissionsResponse {
    /// 用户在当前地域下所有集群中的权限列表
    #[serde(default, deserialize_with = "tencent_cloud_common::null_to_default")]
    pub permissions: Vec<PermissionItem>,
    /// 用户唯一标识符
    pub target_uin: Option<String>,
}

/// `GrantUserPermissionsRequest` 请求参数
///
/// 官方文档：<https://cloud.tencent.com/document/product/457/127539>
#[derive(Debug, Clone, Serialize, Deserialize, Builder)]
#[serde(rename_all = "PascalCase")]
#[non_exhaustive]
pub struct GrantUserPermissionsRequest {
    /// 要授权的用户的唯一标识符（支持子账号 UIN和角色UIN）
    #[builder(into)]
    pub target_uin: String,
    /// 用户最终应拥有的完整权限列表。采用声明式语义，传入的列表代表用户最终应该拥有的全部权限，系统会自动计算差异并执行必要的创建/删除操作。为空或不提供时将清除该用户的所有权限。最大支持 100
    /// 个权限项。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub permissions: Option<Vec<PermissionItem>>,
}

/// 用户权限项，定义用户在集群中的 RBAC 权限绑定
#[derive(Debug, Clone, Serialize, Deserialize, Builder, Default)]
#[serde(rename_all = "PascalCase", default)]
#[non_exhaustive]
pub struct PermissionItem {
    /// 集群 ID
    #[builder(into)]
    pub cluster_id: Option<String>,
    /// 角色名称。预置角色包括：tke:admin（集群管理员）、tke:ops（运维人员）、tke:dev（开发人员）、tke:ro（只读用户）、tke:ns:dev（命名空间开发人员）、tke:ns:ro（命名空间只读用户），其余为用户自定义角色
    #[builder(into)]
    pub role_name: Option<String>,
    /// 授权类型。枚举值：cluster（集群级别权限，对应 ClusterRoleBinding）、namespace（命名空间级别权限，对应 RoleBinding）
    #[builder(into)]
    pub role_type: Option<String>,
    /// 是否为自定义角色，默认 false
    #[builder(into)]
    pub is_custom: Option<bool>,
    /// 命名空间。当 RoleType 为 namespace 时必填
    #[builder(into)]
    pub namespace: Option<String>,
}
