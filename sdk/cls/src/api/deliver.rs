//! Splunk 投递、RemoteWrite 与跨账号投递相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建 Splunk 投递任务（CreateSplunkDeliver）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126749>
    pub async fn create_splunk_deliver(
        &self,
        request: crate::CreateSplunkDeliverRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSplunkDeliverResponse>> {
        let req = new_sdk_request("CreateSplunkDeliver", request);
        self.execute(req).await
    }

    /// 删除 Splunk 投递任务（DeleteSplunkDeliver）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126748>
    pub async fn delete_splunk_deliver(
        &self,
        request: crate::DeleteSplunkDeliverRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSplunkDeliver", request);
        self.execute_no_data(req).await
    }

    /// 获取 Splunk 投递任务列表（DescribeSplunkDelivers）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126747>
    pub async fn describe_splunk_delivers(
        &self,
        request: crate::DescribeSplunkDeliversRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSplunkDeliversResponse>> {
        let req = new_sdk_request("DescribeSplunkDelivers", request);
        self.execute(req).await
    }

    /// Splunk 投递任务预览（DescribeSplunkPreview）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126746>
    pub async fn describe_splunk_preview(
        &self,
        request: crate::DescribeSplunkPreviewRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSplunkPreviewResponse>> {
        let req = new_sdk_request("DescribeSplunkPreview", request);
        self.execute(req).await
    }

    /// 修改 Splunk 投递任务相关信息（ModifySplunkDeliver）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/126745>
    pub async fn modify_splunk_deliver(
        &self,
        request: crate::ModifySplunkDeliverRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySplunkDeliver", request);
        self.execute_no_data(req).await
    }

    /// 获取 RemoteWrite 投递任务列表（DescribeRemoteWriteTasks）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134201>
    pub async fn describe_remote_write_tasks(
        &self,
        request: crate::DescribeRemoteWriteTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRemoteWriteTasksResponse>> {
        let req = new_sdk_request("DescribeRemoteWriteTasks", request);
        self.execute(req).await
    }

    /// 删除 RemoteWrite 任务（DeleteRemoteWriteTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134202>
    pub async fn delete_remote_write_task(
        &self,
        request: crate::DeleteRemoteWriteTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteRemoteWriteTask", request);
        self.execute_no_data(req).await
    }

    /// 创建 RemoteWrite 任务（CreateRemoteWriteTask）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134203>
    pub async fn create_remote_write_task(
        &self,
        request: crate::CreateRemoteWriteTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRemoteWriteTaskResponse>> {
        let req = new_sdk_request("CreateRemoteWriteTask", request);
        self.execute(req).await
    }

    /// 修改 RemoteWrite 任务（ModifyRemoteWriteTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134200>
    pub async fn modify_remote_write_task(
        &self,
        request: crate::ModifyRemoteWriteTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyRemoteWriteTask", request);
        self.execute_no_data(req).await
    }

    /// 新建 CLS 投递任务（CreateCLSDeliverTask）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/138200>
    pub async fn create_cls_deliver_task(
        &self,
        request: crate::CreateCLSDeliverTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCLSDeliverTaskResponse>> {
        let req = new_sdk_request("CreateCLSDeliverTask", request);
        self.execute(req).await
    }

    /// 删除 CLS 投递任务（DeleteCLSDeliverTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/138199>
    pub async fn delete_cls_deliver_task(
        &self,
        request: crate::DeleteCLSDeliverTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteCLSDeliverTask", request);
        self.execute_no_data(req).await
    }

    /// 修改 CLS 投递任务（ModifyCLSDeliverTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/138197>
    pub async fn modify_cls_deliver_task(
        &self,
        request: crate::ModifyCLSDeliverTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyCLSDeliverTask", request);
        self.execute_no_data(req).await
    }

    /// 获取 CLS 投递任务列表（DescribeCLSDeliverTasks）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/138198>
    pub async fn describe_cls_deliver_tasks(
        &self,
        request: crate::DescribeCLSDeliverTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCLSDeliverTasksResponse>> {
        let req = new_sdk_request("DescribeCLSDeliverTasks", request);
        self.execute(req).await
    }
}
