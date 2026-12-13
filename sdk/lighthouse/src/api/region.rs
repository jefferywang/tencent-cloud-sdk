//! 地域相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeRegions 本接口（DescribeRegions）用于查询地域信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/55555>
    pub async fn describe_regions(
        &self,
        request: crate::DescribeRegionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRegionsResponse>> {
        let req = new_sdk_request("DescribeRegions", request);
        self.execute(req).await
    }

    /// DescribeZones 查询地域下可用区
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/57513>
    pub async fn describe_zones(
        &self,
        request: crate::DescribeZonesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeZonesResponse>> {
        let req = new_sdk_request("DescribeZones", request);
        self.execute(req).await
    }
}
