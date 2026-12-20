//! 高性能计算集群相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateHpcCluster 创建高性能计算集群
    /// 官方文档：<https://cloud.tencent.com/document/product/213/83222>
    pub async fn create_hpc_cluster(
        &self,
        request: crate::CreateHpcClusterRequest,
    ) -> SdkResult<SdkResponse<crate::CreateHpcClusterResponse>> {
        let req = new_sdk_request("CreateHpcCluster", request);
        self.execute(req).await
    }

    /// DeleteHpcClusters 当高性能计算集群为空, 即集群内没有任何设备时候, 可以删除该集群。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/83221>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_hpc_clusters(
        &self,
        request: crate::DeleteHpcClustersRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteHpcClusters", request);
        self.execute_no_data(req).await
    }

    /// DescribeHpcClusters 查询高性能集群信息
    /// 官方文档：<https://cloud.tencent.com/document/product/213/83220>
    pub async fn describe_hpc_clusters(
        &self,
        request: crate::DescribeHpcClustersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHpcClustersResponse>> {
        let req = new_sdk_request("DescribeHpcClusters", request);
        self.execute(req).await
    }

    /// ModifyHpcClusterAttribute 修改高性能计算集群属性。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/83219>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_hpc_cluster_attribute(
        &self,
        request: crate::ModifyHpcClusterAttributeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyHpcClusterAttribute", request);
        self.execute_no_data(req).await
    }
}
