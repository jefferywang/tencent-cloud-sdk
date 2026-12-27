//! 查询视图相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 新建查询视图（CreateSearchView）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/130943>
    pub async fn create_search_view(
        &self,
        request: crate::CreateSearchViewRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSearchViewResponse>> {
        let req = new_sdk_request("CreateSearchView", request);
        self.execute(req).await
    }

    /// 删除查询视图（DeleteSearchView）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/130942>
    pub async fn delete_search_view(
        &self,
        request: crate::DeleteSearchViewRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSearchView", request);
        self.execute_no_data(req).await
    }

    /// 修改查询视图（ModifySearchView）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/130940>
    pub async fn modify_search_view(
        &self,
        request: crate::ModifySearchViewRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySearchView", request);
        self.execute_no_data(req).await
    }

    /// 获取查询视图列表（DescribeSearchViews）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/130941>
    pub async fn describe_search_views(
        &self,
        request: crate::DescribeSearchViewsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSearchViewsResponse>> {
        let req = new_sdk_request("DescribeSearchViews", request);
        self.execute(req).await
    }
}
