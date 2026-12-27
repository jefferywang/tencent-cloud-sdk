//! 回档相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 查询云数据库实例可回档的时间范围（DescribeRollbackRangeTime）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/18726>
    pub async fn describe_rollback_range_time(
        &self,
        request: crate::DescribeRollbackRangeTimeRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRollbackRangeTimeResponse>> {
        let req = new_sdk_request("DescribeRollbackRangeTime", request);
        self.execute(req).await
    }

    /// 查询云数据库实例回档任务详情（DescribeRollbackTaskDetail）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/44047>
    pub async fn describe_rollback_task_detail(
        &self,
        request: crate::DescribeRollbackTaskDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRollbackTaskDetailResponse>> {
        let req = new_sdk_request("DescribeRollbackTaskDetail", request);
        self.execute(req).await
    }

    /// 批量回档云数据库实例的库表（StartBatchRollback）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/18725>
    pub async fn start_batch_rollback(
        &self,
        request: crate::StartBatchRollbackRequest,
    ) -> SdkResult<SdkResponse<crate::StartBatchRollbackResponse>> {
        let req = new_sdk_request("StartBatchRollback", request);
        self.execute(req).await
    }

    /// 撤销实例正在进行的回档任务（StopRollback）。
    ///
    /// 该接口返回一个异步任务 ID，撤销结果可以通过 `DescribeAsyncRequestInfo` 查询任务的执行情况。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/50422>
    pub async fn stop_rollback(
        &self,
        request: crate::StopRollbackRequest,
    ) -> SdkResult<SdkResponse<crate::StopRollbackResponse>> {
        let req = new_sdk_request("StopRollback", request);
        self.execute(req).await
    }

    /// 查询用户实例的克隆任务列表（DescribeCloneList）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/50423>
    pub async fn describe_clone_list(
        &self,
        request: crate::DescribeCloneListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCloneListResponse>> {
        let req = new_sdk_request("DescribeCloneList", request);
        self.execute(req).await
    }

    /// 从目标源实例创建一个克隆实例（CreateCloneInstance）。
    ///
    /// 可以指定克隆实例回档到源实例的指定物理备份文件或者指定的回档时间点。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/236/50424>
    pub async fn create_clone_instance(
        &self,
        request: crate::CreateCloneInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCloneInstanceResponse>> {
        let req = new_sdk_request("CreateCloneInstance", request);
        self.execute(req).await
    }
}
