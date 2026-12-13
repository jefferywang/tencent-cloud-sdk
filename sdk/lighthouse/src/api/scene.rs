//! 使用场景相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1207/47579>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// DescribeAllScenes 本接口(DescribeAllScenes)用于查询全地域使用场景列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/83513>
    pub async fn describe_all_scenes(
        &self,
        request: crate::DescribeAllScenesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAllScenesResponse>> {
        let req = new_sdk_request("DescribeAllScenes", request);
        self.execute(req).await
    }

    /// DescribeScenes 本接口(DescribeScenes)用于查看使用场景列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1207/83512>
    pub async fn describe_scenes(
        &self,
        request: crate::DescribeScenesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeScenesResponse>> {
        let req = new_sdk_request("DescribeScenes", request);
        self.execute(req).await
    }
}
