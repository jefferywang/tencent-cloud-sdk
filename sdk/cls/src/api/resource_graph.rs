//! 资源图谱（含数据接入、资源视图）相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建资源图谱（CreateResourceGraph）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137648>
    pub async fn create_resource_graph(
        &self,
        request: crate::CreateResourceGraphRequest,
    ) -> SdkResult<SdkResponse<crate::CreateResourceGraphResponse>> {
        let req = new_sdk_request("CreateResourceGraph", request);
        self.execute(req).await
    }

    /// 删除资源图谱（DeleteResourceGraph）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137647>
    pub async fn delete_resource_graph(
        &self,
        request: crate::DeleteResourceGraphRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteResourceGraph", request);
        self.execute_no_data(req).await
    }

    /// 编辑资源图谱（ModifyResourceGraph）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137643>
    pub async fn modify_resource_graph(
        &self,
        request: crate::ModifyResourceGraphRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyResourceGraph", request);
        self.execute_no_data(req).await
    }

    /// 重试资源图谱（RetryResourceGraph）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137642>
    pub async fn retry_resource_graph(
        &self,
        request: crate::RetryResourceGraphRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RetryResourceGraph", request);
        self.execute_no_data(req).await
    }

    /// 查询资源图谱详情（DescribeResourceGraphDetail）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137646>
    pub async fn describe_resource_graph_detail(
        &self,
        request: crate::DescribeResourceGraphDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphDetailResponse>> {
        let req = new_sdk_request("DescribeResourceGraphDetail", request);
        self.execute(req).await
    }

    /// 查询资源图谱列表（DescribeResourceGraphs）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137644>
    pub async fn describe_resource_graphs(
        &self,
        request: crate::DescribeResourceGraphsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphsResponse>> {
        let req = new_sdk_request("DescribeResourceGraphs", request);
        self.execute(req).await
    }

    /// 查询资源图谱失败详情（DescribeResourceGraphFailureDetail）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137645>
    pub async fn describe_resource_graph_failure_detail(
        &self,
        request: crate::DescribeResourceGraphFailureDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphFailureDetailResponse>> {
        let req = new_sdk_request("DescribeResourceGraphFailureDetail", request);
        self.execute(req).await
    }

    /// 创建资源图谱的产品接入任务（CreateResourceGraphProductIngestTask）。
    ///
    /// eBPF 类产品需提供 eBPF 采集规则，API 类产品仅需指定云产品。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137662>
    pub async fn create_resource_graph_product_ingest_task(
        &self,
        request: crate::CreateResourceGraphProductIngestTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateResourceGraphProductIngestTaskResponse>> {
        let req = new_sdk_request("CreateResourceGraphProductIngestTask", request);
        self.execute(req).await
    }

    /// 删除资源图谱的产品接入任务（DeleteResourceGraphProductIngestTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137661>
    pub async fn delete_resource_graph_product_ingest_task(
        &self,
        request: crate::DeleteResourceGraphProductIngestTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteResourceGraphProductIngestTask", request);
        self.execute_no_data(req).await
    }

    /// 编辑资源图谱的产品接入任务（ModifyResourceGraphProductIngestTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137656>
    pub async fn modify_resource_graph_product_ingest_task(
        &self,
        request: crate::ModifyResourceGraphProductIngestTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyResourceGraphProductIngestTask", request);
        self.execute_no_data(req).await
    }

    /// 重试资源图谱接入任务（RetryResourceGraphProductIngestTask）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137655>
    pub async fn retry_resource_graph_product_ingest_task(
        &self,
        request: crate::RetryResourceGraphProductIngestTaskRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("RetryResourceGraphProductIngestTask", request);
        self.execute_no_data(req).await
    }

    /// 查询资源图谱的产品接入任务详情（DescribeResourceGraphProductIngestTaskDetail）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137659>
    pub async fn describe_resource_graph_product_ingest_task_detail(
        &self,
        request: crate::DescribeResourceGraphProductIngestTaskDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphProductIngestTaskDetailResponse>> {
        let req = new_sdk_request("DescribeResourceGraphProductIngestTaskDetail", request);
        self.execute(req).await
    }

    /// 查询资源图谱的产品接入任务列表（DescribeResourceGraphProductIngestTaskList）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137658>
    pub async fn describe_resource_graph_product_ingest_task_list(
        &self,
        request: crate::DescribeResourceGraphProductIngestTaskListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphProductIngestTaskListResponse>> {
        let req = new_sdk_request("DescribeResourceGraphProductIngestTaskList", request);
        self.execute(req).await
    }

    /// 查询资源图谱接入任务失败详情（DescribeResourceGraphIngestTaskFailureDetail）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137660>
    pub async fn describe_resource_graph_ingest_task_failure_detail(
        &self,
        request: crate::DescribeResourceGraphIngestTaskFailureDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphIngestTaskFailureDetailResponse>> {
        let req = new_sdk_request("DescribeResourceGraphIngestTaskFailureDetail", request);
        self.execute(req).await
    }

    /// 查询资源图谱 TKE 集群接入状态（DescribeResourceGraphTkeClusterStatus）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137657>
    pub async fn describe_resource_graph_tke_cluster_status(
        &self,
        request: crate::DescribeResourceGraphTkeClusterStatusRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphTkeClusterStatusResponse>> {
        let req = new_sdk_request("DescribeResourceGraphTkeClusterStatus", request);
        self.execute(req).await
    }

    /// 查询实体列表（DescribeResourceGraphEntities）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137653>
    pub async fn describe_resource_graph_entities(
        &self,
        request: crate::DescribeResourceGraphEntitiesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphEntitiesResponse>> {
        let req = new_sdk_request("DescribeResourceGraphEntities", request);
        self.execute(req).await
    }

    /// 查询实体依赖拓扑（DescribeResourceGraphEntityDependency）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137652>
    pub async fn describe_resource_graph_entity_dependency(
        &self,
        request: crate::DescribeResourceGraphEntityDependencyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphEntityDependencyResponse>> {
        let req = new_sdk_request("DescribeResourceGraphEntityDependency", request);
        self.execute(req).await
    }

    /// 查询实体详情（DescribeResourceGraphEntityDetail）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137651>
    pub async fn describe_resource_graph_entity_detail(
        &self,
        request: crate::DescribeResourceGraphEntityDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeResourceGraphEntityDetailResponse>> {
        let req = new_sdk_request("DescribeResourceGraphEntityDetail", request);
        self.execute(req).await
    }

    /// 修改资源图谱实体与日志主题关系（ModifyResourceGraphEntityTopicsRelation）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/137650>
    pub async fn modify_resource_graph_entity_topics_relation(
        &self,
        request: crate::ModifyResourceGraphEntityTopicsRelationRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyResourceGraphEntityTopicsRelation", request);
        self.execute_no_data(req).await
    }
}
