//! 任务管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/266/31753>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ManageTask 任务管理。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/51502>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn manage_task(
        &self,
        request: crate::ManageTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ManageTask", request);
        self.execute_no_data(req).await
    }

    /// DescribeTaskDetail 查询任务详情。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33431>
    pub async fn describe_task_detail(
        &self,
        request: crate::DescribeTaskDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTaskDetailResponse>> {
        let req = new_sdk_request("DescribeTaskDetail", request);
        self.execute(req).await
    }

    /// DescribeTasks 获取任务列表。
    /// 官方文档：<https://cloud.tencent.com/document/product/266/33430>
    pub async fn describe_tasks(
        &self,
        request: crate::DescribeTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTasksResponse>> {
        let req = new_sdk_request("DescribeTasks", request);
        self.execute(req).await
    }
}
