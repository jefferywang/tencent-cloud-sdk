//! 安全组相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 安全组批量绑定云数据库实例（AssociateSecurityGroups）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15852>
    pub async fn associate_security_groups(
        &self,
        request: crate::AssociateSecurityGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AssociateSecurityGroups", request);
        self.execute_no_data(req).await
    }

    /// 查询实例的安全组详情（DescribeDBSecurityGroups）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15854>
    pub async fn describe_db_security_groups(
        &self,
        request: crate::DescribeDBSecurityGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDBSecurityGroupsResponse>> {
        let req = new_sdk_request("DescribeDBSecurityGroups", request);
        self.execute(req).await
    }

    /// 查询项目的安全组详情（DescribeProjectSecurityGroups）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15850>
    pub async fn describe_project_security_groups(
        &self,
        request: crate::DescribeProjectSecurityGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeProjectSecurityGroupsResponse>> {
        let req = new_sdk_request("DescribeProjectSecurityGroups", request);
        self.execute(req).await
    }

    /// 安全组批量解绑云数据库实例（DisassociateSecurityGroups）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15851>
    pub async fn disassociate_security_groups(
        &self,
        request: crate::DisassociateSecurityGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisassociateSecurityGroups", request);
        self.execute_no_data(req).await
    }

    /// 修改实例绑定的安全组（ModifyDBInstanceSecurityGroups）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15853>
    pub async fn modify_db_instance_security_groups(
        &self,
        request: crate::ModifyDBInstanceSecurityGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDBInstanceSecurityGroups", request);
        self.execute_no_data(req).await
    }
}
