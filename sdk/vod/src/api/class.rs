//! 媒体分类相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateClass 创建分类。分类层次不可超过 4 级。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31772>
    pub async fn create_class(
        &self,
        request: crate::CreateClassRequest,
    ) -> SdkResult<SdkResponse<crate::CreateClassResponse>> {
        let req = new_sdk_request("CreateClass", request);
        self.execute(req).await
    }

    /// DeleteClass 删除分类。删除分类时，会同时删除其子类。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31771>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_class(
        &self,
        request: crate::DeleteClassRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteClass", request);
        self.execute_no_data(req).await
    }

    /// DescribeAllClass 获取所有分类。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31770>
    pub async fn describe_all_class(
        &self,
        request: crate::DescribeAllClassRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAllClassResponse>> {
        let req = new_sdk_request("DescribeAllClass", request);
        self.execute(req).await
    }

    /// ModifyClass 修改分类。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/31769>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_class(
        &self,
        request: crate::ModifyClassRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyClass", request);
        self.execute_no_data(req).await
    }
}
