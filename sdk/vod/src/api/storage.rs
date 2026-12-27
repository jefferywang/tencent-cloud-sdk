//! 园区管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateStorageRegion 开通某地域的存储。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/72481>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_storage_region(
        &self,
        request: crate::CreateStorageRegionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateStorageRegion", request);
        self.execute_no_data(req).await
    }

    /// DescribeStorageRegions 查询存储地域列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/72480>
    pub async fn describe_storage_regions(
        &self,
        request: crate::DescribeStorageRegionsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeStorageRegionsResponse>> {
        let req = new_sdk_request("DescribeStorageRegions", request);
        self.execute(req).await
    }

    /// ModifyDefaultStorageRegion 设置默认的存储地域。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/72479>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_default_storage_region(
        &self,
        request: crate::ModifyDefaultStorageRegionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDefaultStorageRegion", request);
        self.execute_no_data(req).await
    }
}
