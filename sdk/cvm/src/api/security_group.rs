//! 安全组相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AssociateSecurityGroups 本接口 (AssociateSecurityGroups) 用于绑定安全组到指定实例。 实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 多个安全组绑定至实例后，将以绑定顺序作为优先级顺序依次匹配执行。如需调整安全组优先级，请参见
    /// [调整安全组优先级](https://cloud.tencent.com/document/product/213/42842)。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/31282>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn associate_security_groups(
        &self,
        request: crate::AssociateSecurityGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AssociateSecurityGroups", request);
        self.execute_no_data(req).await
    }

    /// DisassociateSecurityGroups 本接口 (DisassociateSecurityGroups) 用于解绑实例的指定安全组。 实例操作结果可以通过调用
    /// [DescribeInstances](https://cloud.tencent.com/document/api/213/15728)
    /// 接口查询，如果实例的最新操作状态(LatestOperationState)为“SUCCESS”，则代表操作成功。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/31281>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disassociate_security_groups(
        &self,
        request: crate::DisassociateSecurityGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisassociateSecurityGroups", request);
        self.execute_no_data(req).await
    }
}
