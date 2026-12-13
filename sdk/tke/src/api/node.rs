//! 节点相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// AddExistedInstances 添加已经存在的实例到集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/31865>
    pub async fn add_existed_instances(
        &self,
        request: crate::AddExistedInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::AddExistedInstancesResponse>> {
        let req = new_sdk_request("AddExistedInstances", request);
        self.execute(req).await
    }

    /// CheckInstancesUpgradeAble 检查给定节点列表中哪些是可升级的
    /// 官方文档：<https://cloud.tencent.com/document/product/457/50366>
    pub async fn check_instances_upgrade_able(
        &self,
        request: crate::CheckInstancesUpgradeAbleRequest,
    ) -> SdkResult<SdkResponse<crate::CheckInstancesUpgradeAbleResponse>> {
        let req = new_sdk_request("CheckInstancesUpgradeAble", request);
        self.execute(req).await
    }

    /// CreateClusterInstances 扩展(新建)集群节点
    /// 官方文档：<https://cloud.tencent.com/document/product/457/36707>
    pub async fn create_cluster_instances(
        &self,
        request: crate::CreateClusterInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::CreateClusterInstancesResponse>> {
        let req = new_sdk_request("CreateClusterInstances", request);
        self.execute(req).await
    }

    /// DeleteClusterInstances 删除集群中的实例
    /// 官方文档：<https://cloud.tencent.com/document/product/457/31864>
    pub async fn delete_cluster_instances(
        &self,
        request: crate::DeleteClusterInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteClusterInstancesResponse>> {
        let req = new_sdk_request("DeleteClusterInstances", request);
        self.execute(req).await
    }

    /// DescribeClusterInstances 查询集群下节点实例信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/31863>
    pub async fn describe_cluster_instances(
        &self,
        request: crate::DescribeClusterInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterInstancesResponse>> {
        let req = new_sdk_request("DescribeClusterInstances", request);
        self.execute(req).await
    }

    /// DescribeExistedInstances 查询已经存在的节点，判断是否可以加入集群
    /// 官方文档：<https://cloud.tencent.com/document/product/457/36706>
    pub async fn describe_existed_instances(
        &self,
        request: crate::DescribeExistedInstancesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeExistedInstancesResponse>> {
        let req = new_sdk_request("DescribeExistedInstances", request);
        self.execute(req).await
    }
}
