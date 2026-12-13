//! 边缘计算集群相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CheckEdgeClusterCIDR 检查边缘计算集群的CIDR是否冲突
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74870>
    pub async fn check_edge_cluster_cidr(
        &self,
        request: crate::CheckEdgeClusterCIDRRequest,
    ) -> SdkResult<SdkResponse<crate::CheckEdgeClusterCIDRResponse>> {
        let req = new_sdk_request("CheckEdgeClusterCIDR", request);
        self.execute(req).await
    }

    /// CreateECMInstances 创建边缘计算ECM机器
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74869>
    pub async fn create_ecm_instances(
        &self,
        request: crate::CreateECMInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateECMInstancesResponse>> {
        let req = new_sdk_request("CreateECMInstances", request);
        self.execute(req).await
    }

    /// CreateEdgeCVMInstances 创建边缘容器CVM机器
    /// 官方文档：<https://cloud.tencent.com/document/product/457/79153>
    pub async fn create_edge_cvm_instances(
        &self,
        request: crate::CreateEdgeCVMInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateEdgeCVMInstancesResponse>> {
        let req = new_sdk_request("CreateEdgeCVMInstances", request);
        self.execute(req).await
    }

    /// CreateEdgeLogConfig 创建边缘集群日志采集配置
    /// 官方文档：<https://cloud.tencent.com/document/product/457/78055>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_edge_log_config(
        &self,
        request: crate::CreateEdgeLogConfigRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateEdgeLogConfig", request);
        self.execute_no_data(req).await
    }

    /// CreateTKEEdgeCluster 创建边缘计算集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74868>
    pub async fn create_tke_edge_cluster(
        &self,
        request: crate::CreateTKEEdgeClusterRequest,
    ) -> SdkResult<SdkResponse<crate::CreateTKEEdgeClusterResponse>> {
        let req = new_sdk_request("CreateTKEEdgeCluster", request);
        self.execute(req).await
    }

    /// DeleteECMInstances 删除ECM实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74867>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_ecm_instances(
        &self,
        request: crate::DeleteECMInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteECMInstances", request);
        self.execute_no_data(req).await
    }

    /// DeleteEdgeCVMInstances 删除边缘容器CVM实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74866>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_edge_cvm_instances(
        &self,
        request: crate::DeleteEdgeCVMInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteEdgeCVMInstances", request);
        self.execute_no_data(req).await
    }

    /// DeleteEdgeClusterInstances 删除边缘计算实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74865>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_edge_cluster_instances(
        &self,
        request: crate::DeleteEdgeClusterInstancesRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteEdgeClusterInstances", request);
        self.execute_no_data(req).await
    }

    /// DeleteTKEEdgeCluster 删除边缘计算集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74864>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_tke_edge_cluster(
        &self,
        request: crate::DeleteTKEEdgeClusterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteTKEEdgeCluster", request);
        self.execute_no_data(req).await
    }

    /// DescribeAvailableTKEEdgeVersion edge-dashboard
    /// 接口，当前edge产品已完成下线周知，同时edge-dashboard功能已经全部转移至edge-gw，申请将edge-dashboard所有接口先下线 边缘计算支持版本和k8s版本
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74863>
    pub async fn describe_available_tke_edge_version(
        &self,
        request: crate::DescribeAvailableTKEEdgeVersionRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAvailableTKEEdgeVersionResponse>> {
        let req = new_sdk_request("DescribeAvailableTKEEdgeVersion", request);
        self.execute(req).await
    }

    /// DescribeECMInstances 获取ECM实例相关信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74862>
    pub async fn describe_ecm_instances(
        &self,
        request: crate::DescribeECMInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeECMInstancesResponse>> {
        let req = new_sdk_request("DescribeECMInstances", request);
        self.execute(req).await
    }

    /// DescribeEdgeCVMInstances 获取边缘容器CVM实例相关信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74861>
    pub async fn describe_edge_cvm_instances(
        &self,
        request: crate::DescribeEdgeCVMInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEdgeCVMInstancesResponse>> {
        let req = new_sdk_request("DescribeEdgeCVMInstances", request);
        self.execute(req).await
    }

    /// DescribeEdgeClusterInstances 查询边缘计算集群的节点信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74860>
    pub async fn describe_edge_cluster_instances(
        &self,
        request: crate::DescribeEdgeClusterInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEdgeClusterInstancesResponse>> {
        let req = new_sdk_request("DescribeEdgeClusterInstances", request);
        self.execute(req).await
    }

    /// DescribeEdgeClusterUpgradeInfo 可以查询边缘集群升级信息，包含可以升级的组件，当前升级状态和升级错误信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/81249>
    pub async fn describe_edge_cluster_upgrade_info(
        &self,
        request: crate::DescribeEdgeClusterUpgradeInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEdgeClusterUpgradeInfoResponse>> {
        let req = new_sdk_request("DescribeEdgeClusterUpgradeInfo", request);
        self.execute(req).await
    }

    /// DescribeEdgeLogSwitches 获取事件、审计和日志的状态
    /// 官方文档：<https://cloud.tencent.com/document/product/457/78054>
    pub async fn describe_edge_log_switches(
        &self,
        request: crate::DescribeEdgeLogSwitchesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEdgeLogSwitchesResponse>> {
        let req = new_sdk_request("DescribeEdgeLogSwitches", request);
        self.execute(req).await
    }

    /// DescribeTKEEdgeClusterCredential 获取边缘计算集群的认证信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74859>
    pub async fn describe_tke_edge_cluster_credential(
        &self,
        request: crate::DescribeTKEEdgeClusterCredentialRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTKEEdgeClusterCredentialResponse>> {
        let req = new_sdk_request("DescribeTKEEdgeClusterCredential", request);
        self.execute(req).await
    }

    /// DescribeTKEEdgeClusterStatus 获取边缘计算集群的当前状态以及过程信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74858>
    pub async fn describe_tke_edge_cluster_status(
        &self,
        request: crate::DescribeTKEEdgeClusterStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTKEEdgeClusterStatusResponse>> {
        let req = new_sdk_request("DescribeTKEEdgeClusterStatus", request);
        self.execute(req).await
    }

    /// DescribeTKEEdgeClusters 查询边缘集群列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74857>
    pub async fn describe_tke_edge_clusters(
        &self,
        request: crate::DescribeTKEEdgeClustersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTKEEdgeClustersResponse>> {
        let req = new_sdk_request("DescribeTKEEdgeClusters", request);
        self.execute(req).await
    }

    /// DescribeTKEEdgeExternalKubeconfig edge-dashboard
    /// 接口，当前edge产品已完成下线周知，同时edge-dashboard功能已经全部转移至edge-gw，申请将edge-dashboard所有接口先下线
    /// 获取边缘计算外部访问的kubeconfig
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74856>
    pub async fn describe_tke_edge_external_kubeconfig(
        &self,
        request: crate::DescribeTKEEdgeExternalKubeconfigRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTKEEdgeExternalKubeconfigResponse>> {
        let req = new_sdk_request("DescribeTKEEdgeExternalKubeconfig", request);
        self.execute(req).await
    }

    /// DescribeTKEEdgeScript edge-dashboard
    /// 接口，当前edge产品已完成下线周知，同时edge-dashboard功能已经全部转移至edge-gw，申请将edge-dashboard所有接口先下线
    /// 获取边缘脚本链接，此接口用于添加第三方节点，通过下载脚本从而将节点添加到边缘集群。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/70732>
    pub async fn describe_tke_edge_script(
        &self,
        request: crate::DescribeTKEEdgeScriptRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTKEEdgeScriptResponse>> {
        let req = new_sdk_request("DescribeTKEEdgeScript", request);
        self.execute(req).await
    }

    /// ForwardTKEEdgeApplicationRequestV3 操作TKEEdge集群的addon
    /// 官方文档：<https://cloud.tencent.com/document/product/457/76042>
    pub async fn forward_tke_edge_application_request_v3(
        &self,
        request: crate::ForwardTKEEdgeApplicationRequestV3Request,
    ) -> SdkResult<SdkResponse<crate::ForwardTKEEdgeApplicationRequestV3Response>> {
        let req = new_sdk_request("ForwardTKEEdgeApplicationRequestV3", request);
        self.execute(req).await
    }

    /// InstallEdgeLogAgent 在tke@edge集群的边缘节点上安装日志采集组件
    /// 官方文档：<https://cloud.tencent.com/document/product/457/78053>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn install_edge_log_agent(
        &self,
        request: crate::InstallEdgeLogAgentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("InstallEdgeLogAgent", request);
        self.execute_no_data(req).await
    }

    /// UninstallEdgeLogAgent 从tke@edge集群边缘节点上卸载日志采集组件
    /// 官方文档：<https://cloud.tencent.com/document/product/457/78052>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn uninstall_edge_log_agent(
        &self,
        request: crate::UninstallEdgeLogAgentRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UninstallEdgeLogAgent", request);
        self.execute_no_data(req).await
    }

    /// UpdateEdgeClusterVersion 升级边缘集群组件到指定版本，此版本为TKEEdge专用版本。
    /// 官方文档：<https://cloud.tencent.com/document/product/457/81248>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn update_edge_cluster_version(
        &self,
        request: crate::UpdateEdgeClusterVersionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpdateEdgeClusterVersion", request);
        self.execute_no_data(req).await
    }

    /// UpdateTKEEdgeCluster 修改边缘计算集群名称等属性
    /// 官方文档：<https://cloud.tencent.com/document/product/457/74855>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn update_tke_edge_cluster(
        &self,
        request: crate::UpdateTKEEdgeClusterRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpdateTKEEdgeCluster", request);
        self.execute_no_data(req).await
    }
}
