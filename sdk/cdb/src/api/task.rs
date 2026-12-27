//! 任务相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 查询云数据库实例异步任务的执行结果（DescribeAsyncRequestInfo）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/20410>
    pub async fn describe_async_request_info(
        &self,
        request: crate::DescribeAsyncRequestInfoRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAsyncRequestInfoResponse>> {
        let req = new_sdk_request("DescribeAsyncRequestInfo", request);
        self.execute(req).await
    }

    /// 查询云数据库实例任务列表（DescribeTasks）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/15848>
    pub async fn describe_tasks(
        &self,
        request: crate::DescribeTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeTasksResponse>> {
        let req = new_sdk_request("DescribeTasks", request);
        self.execute(req).await
    }
}
