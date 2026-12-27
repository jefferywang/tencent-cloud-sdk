//! 云产品接入与服务开通相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 查看云产品日志投递任务列表（DescribeCloudProductLogTasks）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/117419>
    pub async fn describe_cloud_product_log_tasks(
        &self,
        request: crate::DescribeCloudProductLogTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCloudProductLogTasksResponse>> {
        let req = new_sdk_request("DescribeCloudProductLogTasks", request);
        self.execute(req).await
    }

    /// 创建云产品日志投递（CreateCloudProductLogCollection）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/117421>
    pub async fn create_cloud_product_log_collection(
        &self,
        request: crate::CreateCloudProductLogCollectionRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCloudProductLogCollectionResponse>> {
        let req = new_sdk_request("CreateCloudProductLogCollection", request);
        self.execute(req).await
    }

    /// 删除云产品日志投递（DeleteCloudProductLogCollection）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/117420>
    pub async fn delete_cloud_product_log_collection(
        &self,
        request: crate::DeleteCloudProductLogCollectionRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteCloudProductLogCollectionResponse>> {
        let req = new_sdk_request("DeleteCloudProductLogCollection", request);
        self.execute(req).await
    }

    /// 修改云产品日志投递（ModifyCloudProductLogCollection）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/117418>
    pub async fn modify_cloud_product_log_collection(
        &self,
        request: crate::ModifyCloudProductLogCollectionRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyCloudProductLogCollectionResponse>> {
        let req = new_sdk_request("ModifyCloudProductLogCollection", request);
        self.execute(req).await
    }

    /// 开通日志服务（OpenClsService）。
    ///
    /// 填写任意一个地域均可开通所有地域的 CLS，官方建议使用广州（`ap-guangzhou`）。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/132611>
    pub async fn open_cls_service(
        &self,
        request: crate::OpenClsServiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("OpenClsService", request);
        self.execute_no_data(req).await
    }

    /// 查询日志服务是否开通（GetClsService）。
    ///
    /// 填写任意一个地域均可，官方建议使用广州（`ap-guangzhou`）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/132612>
    pub async fn get_cls_service(
        &self,
        request: crate::GetClsServiceRequest,
    ) -> SdkResult<SdkResponse<crate::GetClsServiceResponse>> {
        let req = new_sdk_request("GetClsService", request);
        self.execute(req).await
    }
}
