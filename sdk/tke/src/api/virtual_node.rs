//! 超级节点相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateClusterVirtualNode 创建按量计费超级节点
    /// 官方文档：<https://cloud.tencent.com/document/product/457/85355>
    pub async fn create_cluster_virtual_node(
        &self,
        request: crate::CreateClusterVirtualNodeRequest,
    ) -> SdkResult<SdkResponse<crate::CreateClusterVirtualNodeResponse>> {
        let req = new_sdk_request("CreateClusterVirtualNode", request);
        self.execute(req).await
    }

    /// CreateClusterVirtualNodePool 创建超级节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/85354>
    pub async fn create_cluster_virtual_node_pool(
        &self,
        request: crate::CreateClusterVirtualNodePoolRequest,
    ) -> SdkResult<SdkResponse<crate::CreateClusterVirtualNodePoolResponse>> {
        let req = new_sdk_request("CreateClusterVirtualNodePool", request);
        self.execute(req).await
    }

    /// DeleteClusterVirtualNode 删除超级节点
    /// 官方文档：<https://cloud.tencent.com/document/product/457/85353>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_virtual_node(
        &self,
        request: crate::DeleteClusterVirtualNodeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterVirtualNode", request);
        self.execute_no_data(req).await
    }

    /// DeleteClusterVirtualNodePool 删除超级节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/85352>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_virtual_node_pool(
        &self,
        request: crate::DeleteClusterVirtualNodePoolRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterVirtualNodePool", request);
        self.execute_no_data(req).await
    }

    /// DescribeClusterVirtualNode 查看超级节点列表，仅支持TKE标准集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/85351>
    pub async fn describe_cluster_virtual_node(
        &self,
        request: crate::DescribeClusterVirtualNodeRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterVirtualNodeResponse>> {
        let req = new_sdk_request("DescribeClusterVirtualNode", request);
        self.execute(req).await
    }

    /// DescribeClusterVirtualNodePools 查看超级节点池列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/85350>
    pub async fn describe_cluster_virtual_node_pools(
        &self,
        request: crate::DescribeClusterVirtualNodePoolsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterVirtualNodePoolsResponse>> {
        let req = new_sdk_request("DescribeClusterVirtualNodePools", request);
        self.execute(req).await
    }

    /// DescribePodChargeInfo 查询正在运行中Pod的计费信息。可以通过 Namespace 和 Name 来查询某个 Pod 的信息，也可以通过 Pod 的 Uid 批量查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/107507>
    pub async fn describe_pod_charge_info(
        &self,
        request: crate::DescribePodChargeInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePodChargeInfoResponse>> {
        let req = new_sdk_request("DescribePodChargeInfo", request);
        self.execute(req).await
    }

    /// DrainClusterVirtualNode 驱逐超级节点
    /// 官方文档：<https://cloud.tencent.com/document/product/457/85349>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn drain_cluster_virtual_node(
        &self,
        request: crate::DrainClusterVirtualNodeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DrainClusterVirtualNode", request);
        self.execute_no_data(req).await
    }

    /// ModifyClusterVirtualNodePool 修改超级节点池
    /// 官方文档：<https://cloud.tencent.com/document/product/457/85348>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_cluster_virtual_node_pool(
        &self,
        request: crate::ModifyClusterVirtualNodePoolRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClusterVirtualNodePool", request);
        self.execute_no_data(req).await
    }
}
