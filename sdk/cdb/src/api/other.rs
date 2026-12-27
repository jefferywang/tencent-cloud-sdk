//! 其他接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 查询金融围拢、独享集群列表（DescribeCageList）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/141408>
    pub async fn describe_cage_list(
        &self,
        request: crate::DescribeCageListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCageListResponse>> {
        let req = new_sdk_request("DescribeCageList", request);
        self.execute(req).await
    }
}
