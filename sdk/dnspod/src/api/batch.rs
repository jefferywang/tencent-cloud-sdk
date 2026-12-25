//! 批量操作相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1427/56194>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateDomainsAnalyticsFile 批量导出域名解析量
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/117025>
    pub async fn create_domains_analytics_file(
        &self,
        request: crate::CreateDomainsAnalyticsFileRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDomainsAnalyticsFileResponse>> {
        let req = new_sdk_request("CreateDomainsAnalyticsFile", request);
        self.execute(req).await
    }

    /// CreateSubDomainsAnalyticsFile 批量导出子域名解析量
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/117024>
    pub async fn create_sub_domains_analytics_file(
        &self,
        request: crate::CreateSubDomainsAnalyticsFileRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSubDomainsAnalyticsFileResponse>> {
        let req = new_sdk_request("CreateSubDomainsAnalyticsFile", request);
        self.execute(req).await
    }

    /// CreateDomainBatch 批量添加域名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56182>
    pub async fn create_domain_batch(
        &self,
        request: crate::CreateDomainBatchRequest,
    ) -> SdkResult<SdkResponse<crate::CreateDomainBatchResponse>> {
        let req = new_sdk_request("CreateDomainBatch", request);
        self.execute(req).await
    }

    /// CreateRecordBatch 批量添加记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56179>
    pub async fn create_record_batch(
        &self,
        request: crate::CreateRecordBatchRequest,
    ) -> SdkResult<SdkResponse<crate::CreateRecordBatchResponse>> {
        let req = new_sdk_request("CreateRecordBatch", request);
        self.execute(req).await
    }

    /// DeleteDomainBatch 批量删除域名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/86549>
    pub async fn delete_domain_batch(
        &self,
        request: crate::DeleteDomainBatchRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteDomainBatchResponse>> {
        let req = new_sdk_request("DeleteDomainBatch", request);
        self.execute(req).await
    }

    /// ModifyDomainCNAMESpeedupStatusBatch 批量修改域名CNAME加速状态
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/124704>
    pub async fn modify_domain_cname_speedup_status_batch(
        &self,
        request: crate::ModifyDomainCNAMESpeedupStatusBatchRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyDomainCNAMESpeedupStatusBatchResponse>> {
        let req = new_sdk_request("ModifyDomainCNAMESpeedupStatusBatch", request);
        self.execute(req).await
    }

    /// ModifyDomainRecursiveStatusBatch 批量修改域名递归解析加速状态
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/124703>
    pub async fn modify_domain_recursive_status_batch(
        &self,
        request: crate::ModifyDomainRecursiveStatusBatchRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyDomainRecursiveStatusBatchResponse>> {
        let req = new_sdk_request("ModifyDomainRecursiveStatusBatch", request);
        self.execute(req).await
    }

    /// DeleteRecordBatch 批量删除解析记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/94422>
    pub async fn delete_record_batch(
        &self,
        request: crate::DeleteRecordBatchRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteRecordBatchResponse>> {
        let req = new_sdk_request("DeleteRecordBatch", request);
        self.execute(req).await
    }

    /// DescribeBatchTask 获取批量操作任务执行详情
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56174>
    pub async fn describe_batch_task(
        &self,
        request: crate::DescribeBatchTaskRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeBatchTaskResponse>> {
        let req = new_sdk_request("DescribeBatchTask", request);
        self.execute(req).await
    }

    /// ModifyRecordBatch 批量修改记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/56156>
    pub async fn modify_record_batch(
        &self,
        request: crate::ModifyRecordBatchRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyRecordBatchResponse>> {
        let req = new_sdk_request("ModifyRecordBatch", request);
        self.execute(req).await
    }

    /// DescribeDomainAndRecordList 批量操作中搜索域名
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/118478>
    pub async fn describe_domain_and_record_list(
        &self,
        request: crate::DescribeDomainAndRecordListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDomainAndRecordListResponse>> {
        let req = new_sdk_request("DescribeDomainAndRecordList", request);
        self.execute(req).await
    }

    /// DescribeFileInfoByJobId 根据批量任务ID获取生成文件信息
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/117023>
    pub async fn describe_file_info_by_job_id(
        &self,
        request: crate::DescribeFileInfoByJobIdRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeFileInfoByJobIdResponse>> {
        let req = new_sdk_request("DescribeFileInfoByJobId", request);
        self.execute(req).await
    }

    /// ModifyRecordBatchV3 批量修改记录
    /// 官方文档：<https://cloud.tencent.com/document/product/1427/130371>
    pub async fn modify_record_batch_v3(
        &self,
        request: crate::ModifyRecordBatchV3Request,
    ) -> SdkResult<SdkResponse<crate::ModifyRecordBatchV3Response>> {
        let req = new_sdk_request("ModifyRecordBatchV3", request);
        self.execute(req).await
    }
}
