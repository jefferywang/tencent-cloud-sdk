//! 节点池相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AddNodeToNodePool 将集群内节点移入节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49437>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn add_node_to_node_pool(
        &self,
        request: crate::AddNodeToNodePoolRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AddNodeToNodePool", request);
        self.execute_no_data(req).await
    }

    /// CreateClusterNodePool 创建节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49436>
    pub async fn create_cluster_node_pool(
        &self,
        request: crate::CreateClusterNodePoolRequest,
    ) -> SdkResult<SdkResponse<crate::CreateClusterNodePoolResponse>> {
        let req = new_sdk_request("CreateClusterNodePool", request);
        self.execute(req).await
    }

    /// DeleteClusterNodePool 删除节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49434>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_node_pool(
        &self,
        request: crate::DeleteClusterNodePoolRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterNodePool", request);
        self.execute_no_data(req).await
    }

    /// DescribeClusterAsGroupOption 集群弹性伸缩配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/40472>
    pub async fn describe_cluster_as_group_option(
        &self,
        request: crate::DescribeClusterAsGroupOptionRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterAsGroupOptionResponse>> {
        let req = new_sdk_request("DescribeClusterAsGroupOption", request);
        self.execute(req).await
    }

    /// DescribeClusterNodePoolDetail 查询节点池详情
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49433>
    pub async fn describe_cluster_node_pool_detail(
        &self,
        request: crate::DescribeClusterNodePoolDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterNodePoolDetailResponse>> {
        let req = new_sdk_request("DescribeClusterNodePoolDetail", request);
        self.execute(req).await
    }

    /// DescribeClusterNodePools 查询节点池列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49432>
    pub async fn describe_cluster_node_pools(
        &self,
        request: crate::DescribeClusterNodePoolsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterNodePoolsResponse>> {
        let req = new_sdk_request("DescribeClusterNodePools", request);
        self.execute(req).await
    }

    /// ModifyClusterAsGroupOptionAttribute 修改集群弹性伸缩属性
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51289>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_as_group_option_attribute(
        &self,
        request: crate::ModifyClusterAsGroupOptionAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterAsGroupOptionAttribute", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterNodePool 编辑节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49431>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_node_pool(
        &self,
        request: crate::ModifyClusterNodePoolRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterNodePool", request);
        self.execute_no_data(req).await
    }

    /// ModifyNodePoolDesiredCapacityAboutAsg 修改节点池关联伸缩组的期望实例数
    /// 官方文档：<https://cloud.tencent.com/document/product/457/51013>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_node_pool_desired_capacity_about_asg(
        &self,
        request: crate::ModifyNodePoolDesiredCapacityAboutAsgRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyNodePoolDesiredCapacityAboutAsg", request);
        self.execute_no_data(req).await
    }

    /// ModifyNodePoolInstanceTypes 修改节点池的机型配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/60598>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_node_pool_instance_types(
        &self,
        request: crate::ModifyNodePoolInstanceTypesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyNodePoolInstanceTypes", request);
        self.execute_no_data(req).await
    }

    /// RemoveNodeFromNodePool 移出节点池节点，但保留在集群内
    /// 官方文档：<https://cloud.tencent.com/document/product/457/49430>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn remove_node_from_node_pool(
        &self,
        request: crate::RemoveNodeFromNodePoolRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RemoveNodeFromNodePool", request);
        self.execute_no_data(req).await
    }

    /// SetNodePoolNodeProtection 仅能设置节点池中处于伸缩组的节点
    /// 官方文档：<https://cloud.tencent.com/document/product/457/53705>
    pub async fn set_node_pool_node_protection(
        &self,
        request: crate::SetNodePoolNodeProtectionRequest,
    ) -> SdkResult<SdkResponse<crate::SetNodePoolNodeProtectionResponse>> {
        let req = new_sdk_request("SetNodePoolNodeProtection", request);
        self.execute(req).await
    }
}
