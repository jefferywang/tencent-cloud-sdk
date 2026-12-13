//! 网络相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AddClusterCIDR 给GR集群增加可用的ClusterCIDR（开白才能使用此功能，如需要请联系我们）
    /// 官方文档：<https://cloud.tencent.com/document/product/457/59036>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn add_cluster_cidr(
        &self,
        request: crate::AddClusterCIDRRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AddClusterCIDR", request);
        self.execute_no_data(req).await
    }

    /// AddVpcCniSubnets 针对VPC-CNI模式的集群，增加集群容器网络可使用的子网
    /// 官方文档：<https://cloud.tencent.com/document/product/457/56371>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn add_vpc_cni_subnets(
        &self,
        request: crate::AddVpcCniSubnetsRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("AddVpcCniSubnets", request);
        self.execute_no_data(req).await
    }

    /// CreateClusterRoute 创建集群路由
    /// 官方文档：<https://cloud.tencent.com/document/product/457/37186>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_cluster_route(
        &self,
        request: crate::CreateClusterRouteRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateClusterRoute", request);
        self.execute_no_data(req).await
    }

    /// CreateClusterRouteTable 创建集群路由表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/37185>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_cluster_route_table(
        &self,
        request: crate::CreateClusterRouteTableRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateClusterRouteTable", request);
        self.execute_no_data(req).await
    }

    /// DeleteClusterRoute 删除集群路由
    /// 官方文档：<https://cloud.tencent.com/document/product/457/37184>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_route(
        &self,
        request: crate::DeleteClusterRouteRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterRoute", request);
        self.execute_no_data(req).await
    }

    /// DeleteClusterRouteTable 删除集群路由表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/37183>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_cluster_route_table(
        &self,
        request: crate::DeleteClusterRouteTableRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClusterRouteTable", request);
        self.execute_no_data(req).await
    }

    /// DescribeClusterRouteTables 查询集群路由表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/37182>
    pub async fn describe_cluster_route_tables(
        &self,
        request: crate::DescribeClusterRouteTablesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterRouteTablesResponse>> {
        let req = new_sdk_request("DescribeClusterRouteTables", request);
        self.execute(req).await
    }

    /// DescribeClusterRoutes 查询集群路由
    /// 官方文档：<https://cloud.tencent.com/document/product/457/37181>
    pub async fn describe_cluster_routes(
        &self,
        request: crate::DescribeClusterRoutesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterRoutesResponse>> {
        let req = new_sdk_request("DescribeClusterRoutes", request);
        self.execute(req).await
    }

    /// DescribeEnableVpcCniProgress 本接口用于查询开启vpc-cni模式的任务进度
    /// 官方文档：<https://cloud.tencent.com/document/product/457/55758>
    pub async fn describe_enable_vpc_cni_progress(
        &self,
        request: crate::DescribeEnableVpcCniProgressRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeEnableVpcCniProgressResponse>> {
        let req = new_sdk_request("DescribeEnableVpcCniProgress", request);
        self.execute(req).await
    }

    /// DescribeIPAMD 获取eniipamd组件信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/101765>
    pub async fn describe_ipamd(
        &self,
        request: crate::DescribeIPAMDRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeIPAMDResponse>> {
        let req = new_sdk_request("DescribeIPAMD", request);
        self.execute(req).await
    }

    /// DescribeRouteTableConflicts 查询路由表冲突列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/37180>
    pub async fn describe_route_table_conflicts(
        &self,
        request: crate::DescribeRouteTableConflictsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRouteTableConflictsResponse>> {
        let req = new_sdk_request("DescribeRouteTableConflicts", request);
        self.execute(req).await
    }

    /// DescribeVpcCniPodLimits 本接口查询当前用户和地域在指定可用区下的机型可支持的最大 TKE VPC-CNI 网络模式的 Pod 数量
    /// 官方文档：<https://cloud.tencent.com/document/product/457/59275>
    pub async fn describe_vpc_cni_pod_limits(
        &self,
        request: crate::DescribeVpcCniPodLimitsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeVpcCniPodLimitsResponse>> {
        let req = new_sdk_request("DescribeVpcCniPodLimits", request);
        self.execute(req).await
    }

    /// DisableVpcCniNetworkType 提供给附加了VPC-CNI能力的Global-Route集群关闭VPC-CNI
    /// 官方文档：<https://cloud.tencent.com/document/product/457/59035>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn disable_vpc_cni_network_type(
        &self,
        request: crate::DisableVpcCniNetworkTypeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DisableVpcCniNetworkType", request);
        self.execute_no_data(req).await
    }

    /// EnableVpcCniNetworkType GR集群可以通过本接口附加vpc-cni容器网络插件，开启vpc-cni容器网络能力
    /// 官方文档：<https://cloud.tencent.com/document/product/457/55757>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn enable_vpc_cni_network_type(
        &self,
        request: crate::EnableVpcCniNetworkTypeRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("EnableVpcCniNetworkType", request);
        self.execute_no_data(req).await
    }
}
