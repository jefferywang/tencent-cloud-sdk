//! 诊断工具相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeIPRegion 该接口可用于查询 IP 是否为 EdgeOne IP。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/102227>
    pub async fn describe_ip_region(
        &self,
        request: crate::DescribeIPRegionRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeIPRegionResponse>> {
        let req = new_sdk_request("DescribeIPRegion", request);
        self.execute(req).await
    }
}
