//! 权限管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DeleteUserPermissions 使用请求中提供的权限集合，删除用户对应的权限
    /// 官方文档：<https://cloud.tencent.com/document/product/457/127541>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_user_permissions(
        &self,
        request: crate::DeleteUserPermissionsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteUserPermissions", request);
        self.execute_no_data(req).await
    }

    /// DescribeUserPermissions 查询一个指定用户在当前地域下所有 TKE 集群中的聚合权限信息。返回用户在各集群中的 ClusterRoleBinding 和
    /// RoleBinding 信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/127540>
    pub async fn describe_user_permissions(
        &self,
        request: crate::DescribeUserPermissionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeUserPermissionsResponse>> {
        let req = new_sdk_request("DescribeUserPermissions", request);
        self.execute(req).await
    }

    /// GrantUserPermissions 使用请求中提供的权限集合，为用户授予对应的 RBAC 权限。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/127539>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn grant_user_permissions(
        &self,
        request: crate::GrantUserPermissionsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("GrantUserPermissions", request);
        self.execute_no_data(req).await
    }
}
