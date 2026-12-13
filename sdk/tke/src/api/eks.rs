//! 弹性集群相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateEKSCluster 创建弹性集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/52353>
    pub async fn create_eks_cluster(
        &self,
        request: crate::CreateEKSClusterRequest,
    ) -> SdkResult<SdkResponse<crate::CreateEKSClusterResponse>> {
        let req = new_sdk_request("CreateEKSCluster", request);
        self.execute(req).await
    }

    /// CreateEksLogConfig 为弹性集群创建日志采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/102409>
    pub async fn create_eks_log_config(
        &self,
        request: crate::CreateEksLogConfigRequest,
    ) -> SdkResult<SdkResponse<crate::CreateEksLogConfigResponse>> {
        let req = new_sdk_request("CreateEksLogConfig", request);
        self.execute(req).await
    }

    /// DeleteEKSCluster 删除弹性集群(yunapiv3)
    /// 官方文档：<https://cloud.tencent.com/document/product/457/52352>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_eks_cluster(
        &self,
        request: crate::DeleteEKSClusterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteEKSCluster", request);
        self.execute_no_data(req).await
    }

    /// DescribeEKSClusterCredential 获取弹性容器集群的接入认证信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/52351>
    pub async fn describe_eks_cluster_credential(
        &self,
        request: crate::DescribeEKSClusterCredentialRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEKSClusterCredentialResponse>> {
        let req = new_sdk_request("DescribeEKSClusterCredential", request);
        self.execute(req).await
    }

    /// DescribeEKSClusters 查询弹性集群列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/52350>
    pub async fn describe_eks_clusters(
        &self,
        request: crate::DescribeEKSClustersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEKSClustersResponse>> {
        let req = new_sdk_request("DescribeEKSClusters", request);
        self.execute(req).await
    }

    /// DescribePostNodeResources 包括 Pod 资源统计和绑定的预留券资源统计。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/99168>
    pub async fn describe_post_node_resources(
        &self,
        request: crate::DescribePostNodeResourcesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePostNodeResourcesResponse>> {
        let req = new_sdk_request("DescribePostNodeResources", request);
        self.execute(req).await
    }

    /// EnableEksEventPersistence Eks集群开启事件持久化功能
    /// 官方文档：<https://cloud.tencent.com/document/product/457/127837>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_eks_event_persistence(
        &self,
        request: crate::EnableEksEventPersistenceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableEksEventPersistence", request);
        self.execute_no_data(req).await
    }

    /// UpdateEKSCluster 修改弹性集群名称等属性
    /// 官方文档：<https://cloud.tencent.com/document/product/457/52349>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn update_eks_cluster(
        &self,
        request: crate::UpdateEKSClusterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpdateEKSCluster", request);
        self.execute_no_data(req).await
    }
}
