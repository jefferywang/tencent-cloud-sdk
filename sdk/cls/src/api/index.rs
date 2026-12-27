//! 索引相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建索引（CreateIndex）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56445>
    pub async fn create_index(
        &self,
        request: crate::CreateIndexRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateIndex", request);
        self.execute_no_data(req).await
    }

    /// 删除日志主题的索引配置（DeleteIndex）。
    ///
    /// 删除索引配置后将无法检索和查询采集到的日志。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56444>
    pub async fn delete_index(
        &self,
        request: crate::DeleteIndexRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteIndex", request);
        self.execute_no_data(req).await
    }

    /// 修改索引配置（ModifyIndex）。
    ///
    /// 除受默认接口请求频率限制外，针对单个日志主题的并发数不能超过 1，
    /// 即同一时间同一个日志主题只能有一个正在执行的索引配置修改操作。
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56442>
    pub async fn modify_index(
        &self,
        request: crate::ModifyIndexRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyIndex", request);
        self.execute_no_data(req).await
    }

    /// 获取索引配置信息（DescribeIndex）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/56443>
    pub async fn describe_index(
        &self,
        request: crate::DescribeIndexRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeIndexResponse>> {
        let req = new_sdk_request("DescribeIndex", request);
        self.execute(req).await
    }

    /// 创建重建索引任务（CreateRebuildIndexTask）。
    ///
    /// 建议提前使用 [`Client::estimate_rebuild_index_task`] 评估涉及的数据量及耗时，
    /// 避免因数据量过大导致费用成本过高或耗时过长。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/127536>
    pub async fn create_rebuild_index_task(
        &self,
        request: crate::CreateRebuildIndexTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRebuildIndexTaskResponse>> {
        let req = new_sdk_request("CreateRebuildIndexTask", request);
        self.execute(req).await
    }

    /// 取消重建索引任务（CancelRebuildIndexTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/127537>
    pub async fn cancel_rebuild_index_task(
        &self,
        request: crate::CancelRebuildIndexTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CancelRebuildIndexTask", request);
        self.execute_no_data(req).await
    }

    /// 预估重建索引任务（EstimateRebuildIndexTask）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/127534>
    pub async fn estimate_rebuild_index_task(
        &self,
        request: crate::EstimateRebuildIndexTaskRequest,
    ) -> SdkResult<SdkResponse<crate::EstimateRebuildIndexTaskResponse>> {
        let req = new_sdk_request("EstimateRebuildIndexTask", request);
        self.execute(req).await
    }

    /// 获取重建索引任务列表（DescribeRebuildIndexTasks）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/127535>
    pub async fn describe_rebuild_index_tasks(
        &self,
        request: crate::DescribeRebuildIndexTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeRebuildIndexTasksResponse>> {
        let req = new_sdk_request("DescribeRebuildIndexTasks", request);
        self.execute(req).await
    }
}
