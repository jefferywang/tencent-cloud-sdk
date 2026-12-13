//! 地域相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/213/15689>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeRegions
    /// 本接口(DescribeRegions)用于查询地域信息。因平台策略原因，该接口暂时停止更新，为确保您正常调用，可切换至新链接：https://cloud.tencent.com/document/product/1596/77930。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15708>
    pub async fn describe_regions(
        &self,
        request: crate::DescribeRegionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRegionsResponse>> {
        let req = new_sdk_request("DescribeRegions", request);
        self.execute(req).await
    }

    /// DescribeZones 本接口(DescribeZones)用于查询可用区信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/213/15707>
    pub async fn describe_zones(
        &self,
        request: crate::DescribeZonesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeZonesResponse>> {
        let req = new_sdk_request("DescribeZones", request);
        self.execute(req).await
    }
}
