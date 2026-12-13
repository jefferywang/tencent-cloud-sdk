//! 应用市场相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CancelClusterRelease 在应用市场中取消安装失败的应用
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83759>
    pub async fn cancel_cluster_release(
        &self,
        request: crate::CancelClusterReleaseRequest,
    ) -> SdkResult<SdkResponse<crate::CancelClusterReleaseResponse>> {
        let req = new_sdk_request("CancelClusterRelease", request);
        self.execute(req).await
    }

    /// CreateClusterRelease 集群创建应用
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83554>
    pub async fn create_cluster_release(
        &self,
        request: crate::CreateClusterReleaseRequest,
    ) -> SdkResult<SdkResponse<crate::CreateClusterReleaseResponse>> {
        let req = new_sdk_request("CreateClusterRelease", request);
        self.execute(req).await
    }

    /// DescribeClusterPendingReleases 在应用市场中查询正在安装中的应用列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83758>
    pub async fn describe_cluster_pending_releases(
        &self,
        request: crate::DescribeClusterPendingReleasesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterPendingReleasesResponse>> {
        let req = new_sdk_request("DescribeClusterPendingReleases", request);
        self.execute(req).await
    }

    /// DescribeClusterReleaseDetails 查询通过应用市场安装的某个应用详情
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83757>
    pub async fn describe_cluster_release_details(
        &self,
        request: crate::DescribeClusterReleaseDetailsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterReleaseDetailsResponse>> {
        let req = new_sdk_request("DescribeClusterReleaseDetails", request);
        self.execute(req).await
    }

    /// DescribeClusterReleaseHistory 查询集群在应用市场中某个已安装应用的版本历史
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83756>
    pub async fn describe_cluster_release_history(
        &self,
        request: crate::DescribeClusterReleaseHistoryRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterReleaseHistoryResponse>> {
        let req = new_sdk_request("DescribeClusterReleaseHistory", request);
        self.execute(req).await
    }

    /// DescribeClusterReleases 查询集群在应用市场中已安装应用列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83755>
    pub async fn describe_cluster_releases(
        &self,
        request: crate::DescribeClusterReleasesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterReleasesResponse>> {
        let req = new_sdk_request("DescribeClusterReleases", request);
        self.execute(req).await
    }

    /// RollbackClusterRelease 在应用市场中集群回滚应用至某个历史版本
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83754>
    pub async fn rollback_cluster_release(
        &self,
        request: crate::RollbackClusterReleaseRequest,
    ) -> SdkResult<SdkResponse<crate::RollbackClusterReleaseResponse>> {
        let req = new_sdk_request("RollbackClusterRelease", request);
        self.execute(req).await
    }

    /// UninstallClusterRelease 在应用市场中集群删除某个应用
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83753>
    pub async fn uninstall_cluster_release(
        &self,
        request: crate::UninstallClusterReleaseRequest,
    ) -> SdkResult<SdkResponse<crate::UninstallClusterReleaseResponse>> {
        let req = new_sdk_request("UninstallClusterRelease", request);
        self.execute(req).await
    }

    /// UpgradeClusterRelease 升级集群中已安装的应用
    /// 官方文档：<https://cloud.tencent.com/document/product/457/83752>
    pub async fn upgrade_cluster_release(
        &self,
        request: crate::UpgradeClusterReleaseRequest,
    ) -> SdkResult<SdkResponse<crate::UpgradeClusterReleaseResponse>> {
        let req = new_sdk_request("UpgradeClusterRelease", request);
        self.execute(req).await
    }
}
