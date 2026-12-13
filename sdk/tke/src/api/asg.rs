//! 伸缩组相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DeleteClusterAsGroups 删除集群伸缩组
    /// 官方文档：<https://cloud.tencent.com/document/product/457/37978>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_as_groups(
        &self,
        request: crate::DeleteClusterAsGroupsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterAsGroups", request);
        self.execute_no_data(req).await
    }

    /// DescribeClusterAsGroups 集群关联的伸缩组列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/40471>
    pub async fn describe_cluster_as_groups(
        &self,
        request: crate::DescribeClusterAsGroupsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterAsGroupsResponse>> {
        let req = new_sdk_request("DescribeClusterAsGroups", request);
        self.execute(req).await
    }

    /// ModifyClusterAsGroupAttribute 修改集群伸缩组属性
    /// 官方文档：<https://cloud.tencent.com/document/product/457/40470>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_as_group_attribute(
        &self,
        request: crate::ModifyClusterAsGroupAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterAsGroupAttribute", request);
        self.execute_no_data(req).await
    }
}
