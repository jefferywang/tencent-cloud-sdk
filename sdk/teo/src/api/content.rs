//! 内容管理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreatePrefetchTask 创建预热任务
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80704>
    pub async fn create_prefetch_task(
        &self,
        request: crate::CreatePrefetchTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePrefetchTaskResponse>> {
        let req = new_sdk_request("CreatePrefetchTask", request);
        self.execute(req).await
    }

    /// CreatePurgeTask 当源站资源更新，但节点缓存 TTL 未过期时，用户仍会访问到旧的资源，此时可以通过该接口实现节点资源更新。触发更新的方法有以下两种：
    /// 直接删除：不做任何校验，直接删除节点缓存，用户请求时触发回源拉取； 标记过期：将节点资源置为过期，用户请求时触发回源校验，即发送带有 If-None-Match 和
    /// If-Modified-Since 头部的 HTTP 条件请求。若源站响应 200，则节点会回源拉取新的资源并更新缓存；若源站响应 304，则节点不会更新缓存；
    /// 清除缓存任务详情请查看[清除缓存](https://cloud.tencent.com/document/product/1552/70759)。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80703>
    pub async fn create_purge_task(
        &self,
        request: crate::CreatePurgeTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreatePurgeTaskResponse>> {
        let req = new_sdk_request("CreatePurgeTask", request);
        self.execute(req).await
    }

    /// DescribeContentQuota 查询内容管理接口配额
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80701>
    pub async fn describe_content_quota(
        &self,
        request: crate::DescribeContentQuotaRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeContentQuotaResponse>> {
        let req = new_sdk_request("DescribeContentQuota", request);
        self.execute(req).await
    }

    /// DescribePrefetchOriginLimit 本接口用于查询回源限速限制，该功能白名单内测中。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/126842>
    pub async fn describe_prefetch_origin_limit(
        &self,
        request: crate::DescribePrefetchOriginLimitRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrefetchOriginLimitResponse>> {
        let req = new_sdk_request("DescribePrefetchOriginLimit", request);
        self.execute(req).await
    }

    /// DescribePrefetchTasks DescribePrefetchTasks 用于查询预热任务提交历史记录及执行进度，通过 CreatePrefetchTasks
    /// 接口提交的任务可通过此接口进行查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80700>
    pub async fn describe_prefetch_tasks(
        &self,
        request: crate::DescribePrefetchTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePrefetchTasksResponse>> {
        let req = new_sdk_request("DescribePrefetchTasks", request);
        self.execute(req).await
    }

    /// DescribePurgeTasks DescribePurgeTasks 用于查询提交的 URL 刷新、目录刷新记录及执行进度，通过 CreatePurgeTasks
    /// 接口提交的任务均可通过此接口进行查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/80699>
    pub async fn describe_purge_tasks(
        &self,
        request: crate::DescribePurgeTasksRequest,
    ) -> SdkResult<SdkResponse<crate::DescribePurgeTasksResponse>> {
        let req = new_sdk_request("DescribePurgeTasks", request);
        self.execute(req).await
    }

    /// ModifyPrefetchOriginLimit 本接口用于配置回源限速限制，该功能白名单内测中。 可通过此接口创建、修改与删除预热回源限速限制，每个账号最多支持 100 条限制。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/126841>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_prefetch_origin_limit(
        &self,
        request: crate::ModifyPrefetchOriginLimitRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyPrefetchOriginLimit", request);
        self.execute_no_data(req).await
    }
}
