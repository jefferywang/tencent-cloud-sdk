//! 集群巡检相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/457/31853>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeClusterInspectionResultsOverview 查询用户单个Region下的所有集群巡检结果概览信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/91059>
    pub async fn describe_cluster_inspection_results_overview(
        &self,
        request: crate::DescribeClusterInspectionResultsOverviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeClusterInspectionResultsOverviewResponse>> {
        let req = new_sdk_request("DescribeClusterInspectionResultsOverview", request);
        self.execute(req).await
    }

    /// ListClusterInspectionResults 查询指定集群的巡检结果信息
    /// 官方文档：<https://cloud.tencent.com/document/product/457/91058>
    pub async fn list_cluster_inspection_results(
        &self,
        request: crate::ListClusterInspectionResultsRequest,
    ) -> SdkResult<SdkResponse<crate::ListClusterInspectionResultsResponse>> {
        let req = new_sdk_request("ListClusterInspectionResults", request);
        self.execute(req).await
    }

    /// ListClusterInspectionResultsItems 查询集群巡检结果历史列表
    /// 官方文档：<https://cloud.tencent.com/document/product/457/91057>
    pub async fn list_cluster_inspection_results_items(
        &self,
        request: crate::ListClusterInspectionResultsItemsRequest,
    ) -> SdkResult<SdkResponse<crate::ListClusterInspectionResultsItemsResponse>> {
        let req = new_sdk_request("ListClusterInspectionResultsItems", request);
        self.execute(req).await
    }
}
