//! 自定义响应页面相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateCustomizeErrorPage 创建自定义响应页面。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/107118>
    pub async fn create_customize_error_page(
        &self,
        request: crate::CreateCustomizeErrorPageRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCustomizeErrorPageResponse>> {
        let req = new_sdk_request("CreateCustomizeErrorPage", request);
        self.execute(req).await
    }

    /// DeleteCustomErrorPage 删除自定义响应页面。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/107117>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_custom_error_page(
        &self,
        request: crate::DeleteCustomErrorPageRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteCustomErrorPage", request);
        self.execute_no_data(req).await
    }

    /// DescribeCustomErrorPages 查询自定义错误页列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/107116>
    pub async fn describe_custom_error_pages(
        &self,
        request: crate::DescribeCustomErrorPagesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCustomErrorPagesResponse>> {
        let req = new_sdk_request("DescribeCustomErrorPages", request);
        self.execute(req).await
    }

    /// ModifyCustomErrorPage 修改自定义响应页面。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/107115>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_custom_error_page(
        &self,
        request: crate::ModifyCustomErrorPageRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyCustomErrorPage", request);
        self.execute_no_data(req).await
    }
}
