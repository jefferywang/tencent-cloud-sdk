//! 投递 COS、SCF、DLC 任务相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 新建投递到 COS 的任务（CreateShipper）。
    ///
    /// 使用此接口前，需要检查是否配置了投递 COS 的角色和权限，
    /// 参考 [投递权限查看和配置](https://cloud.tencent.com/document/product/614/71623)。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58747>
    pub async fn create_shipper(
        &self,
        request: crate::CreateShipperRequest,
    ) -> SdkResult<SdkResponse<crate::CreateShipperResponse>> {
        let req = new_sdk_request("CreateShipper", request);
        self.execute(req).await
    }

    /// 删除投递 COS 任务（DeleteShipper）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58746>
    pub async fn delete_shipper(
        &self,
        request: crate::DeleteShipperRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteShipper", request);
        self.execute_no_data(req).await
    }

    /// 修改现有的投递规则（ModifyShipper）。
    ///
    /// 如果使用此接口，需要自行处理 CLS 对指定 bucket 的写权限。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58743>
    pub async fn modify_shipper(
        &self,
        request: crate::ModifyShipperRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyShipper", request);
        self.execute_no_data(req).await
    }

    /// 获取投递到 COS 的任务配置信息（DescribeShippers）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58744>
    pub async fn describe_shippers(
        &self,
        request: crate::DescribeShippersRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeShippersResponse>> {
        let req = new_sdk_request("DescribeShippers", request);
        self.execute(req).await
    }

    /// 获取投递任务列表（DescribeShipperTasks）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58745>
    pub async fn describe_shipper_tasks(
        &self,
        request: crate::DescribeShipperTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeShipperTasksResponse>> {
        let req = new_sdk_request("DescribeShipperTasks", request);
        self.execute(req).await
    }

    /// 重试失败的投递任务（RetryShipperTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/58742>
    pub async fn retry_shipper_task(
        &self,
        request: crate::RetryShipperTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RetryShipperTask", request);
        self.execute_no_data(req).await
    }

    /// 创建投递 SCF 任务（CreateDeliverCloudFunction）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/101967>
    pub async fn create_deliver_cloud_function(
        &self,
        request: crate::CreateDeliverCloudFunctionRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateDeliverCloudFunction", request);
        self.execute_no_data(req).await
    }

    /// 创建 DLC 投递任务（CreateDlcDeliver）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/125886>
    pub async fn create_dlc_deliver(
        &self,
        request: crate::CreateDlcDeliverRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDlcDeliverResponse>> {
        let req = new_sdk_request("CreateDlcDeliver", request);
        self.execute(req).await
    }

    /// 删除 DLC 投递任务（DeleteDlcDeliver）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/125885>
    pub async fn delete_dlc_deliver(
        &self,
        request: crate::DeleteDlcDeliverRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteDlcDeliver", request);
        self.execute_no_data(req).await
    }

    /// 修改 DLC 投递任务（ModifyDlcDeliver）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/125883>
    pub async fn modify_dlc_deliver(
        &self,
        request: crate::ModifyDlcDeliverRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyDlcDeliver", request);
        self.execute_no_data(req).await
    }

    /// 获取 DLC 投递任务列表（DescribeDlcDelivers）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/125884>
    pub async fn describe_dlc_delivers(
        &self,
        request: crate::DescribeDlcDeliversRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDlcDeliversResponse>> {
        let req = new_sdk_request("DescribeDlcDelivers", request);
        self.execute(req).await
    }
}
