//! 置放群组相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateDisasterRecoverGroup 本接口
    /// (CreateDisasterRecoverGroup)用于创建[分散置放群组](https://cloud.tencent.com/document/product/213/15486)。创建好的置放群组，可在[创建实例](https://cloud.tencent.com/document/api/213/15730)时指定。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/17813>
    pub async fn create_disaster_recover_group(
        &self,
        request: crate::CreateDisasterRecoverGroupRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDisasterRecoverGroupResponse>> {
        let req = new_sdk_request("CreateDisasterRecoverGroup", request);
        self.execute(req).await
    }

    /// DeleteDisasterRecoverGroups 本接口
    /// (DeleteDisasterRecoverGroups)用于删除[分散置放群组](https://cloud.tencent.com/document/product/213/15486)。只有空的置放群组才能被删除，非空的群组需要先销毁组内所有云服务器，才能执行删除操作，不然会产生删除置放群组失败的错误。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/17812>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_disaster_recover_groups(
        &self,
        request: crate::DeleteDisasterRecoverGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDisasterRecoverGroups", request);
        self.execute_no_data(req).await
    }

    /// DeleteInstancesDisasterRecoverGroups 本接口 (DeleteInstancesDisasterRecoverGroups)
    /// 用于将云服务器实例从指定的置放群组中批量移除。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/130154>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_instances_disaster_recover_groups(
        &self,
        request: crate::DeleteInstancesDisasterRecoverGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteInstancesDisasterRecoverGroups", request);
        self.execute_no_data(req).await
    }

    /// DescribeDisasterRecoverGroupQuota 本接口
    /// (DescribeDisasterRecoverGroupQuota)用于查询[分散置放群组](https://cloud.tencent.com/document/product/213/15486)配额。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/17811>
    pub async fn describe_disaster_recover_group_quota(
        &self,
        request: crate::DescribeDisasterRecoverGroupQuotaRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDisasterRecoverGroupQuotaResponse>> {
        let req = new_sdk_request("DescribeDisasterRecoverGroupQuota", request);
        self.execute(req).await
    }

    /// DescribeDisasterRecoverGroups 本接口
    /// (DescribeDisasterRecoverGroups)用于查询[分散置放群组](https://cloud.tencent.com/document/product/213/15486)信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/17810>
    pub async fn describe_disaster_recover_groups(
        &self,
        request: crate::DescribeDisasterRecoverGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDisasterRecoverGroupsResponse>> {
        let req = new_sdk_request("DescribeDisasterRecoverGroups", request);
        self.execute(req).await
    }

    /// ModifyDisasterRecoverGroupAttribute 本接口
    /// (ModifyDisasterRecoverGroupAttribute)用于修改[分散置放群组](https://cloud.tencent.com/document/product/213/15486)属性。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/17809>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_disaster_recover_group_attribute(
        &self,
        request: crate::ModifyDisasterRecoverGroupAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDisasterRecoverGroupAttribute", request);
        self.execute_no_data(req).await
    }
}
