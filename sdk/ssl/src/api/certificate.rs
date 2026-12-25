//! 证书相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/400/41681>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// ApplyCertificate 申请免费证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41678>
    pub async fn apply_certificate(
        &self,
        request: crate::ApplyCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::ApplyCertificateResponse>> {
        let req = new_sdk_request("ApplyCertificate", request);
        self.execute(req).await
    }

    /// CancelAuditCertificate 取消证书审核
    /// 官方文档：<https://cloud.tencent.com/document/product/400/98528>
    pub async fn cancel_audit_certificate(
        &self,
        request: crate::CancelAuditCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::CancelAuditCertificateResponse>> {
        let req = new_sdk_request("CancelAuditCertificate", request);
        self.execute(req).await
    }

    /// CancelCertificateOrder 取消证书订单
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41677>
    pub async fn cancel_certificate_order(
        &self,
        request: crate::CancelCertificateOrderRequest,
    ) -> SdkResult<SdkResponse<crate::CancelCertificateOrderResponse>> {
        let req = new_sdk_request("CancelCertificateOrder", request);
        self.execute(req).await
    }

    /// CheckCertificateDomainVerification 检查证书域名验证结果
    /// 官方文档：<https://cloud.tencent.com/document/product/400/110688>
    pub async fn check_certificate_domain_verification(
        &self,
        request: crate::CheckCertificateDomainVerificationRequest,
    ) -> SdkResult<SdkResponse<crate::CheckCertificateDomainVerificationResponse>> {
        let req = new_sdk_request("CheckCertificateDomainVerification", request);
        self.execute(req).await
    }

    /// CommitCertificateInformation 提交证书订单
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41676>
    pub async fn commit_certificate_information(
        &self,
        request: crate::CommitCertificateInformationRequest,
    ) -> SdkResult<SdkResponse<crate::CommitCertificateInformationResponse>> {
        let req = new_sdk_request("CommitCertificateInformation", request);
        self.execute(req).await
    }

    /// CompleteCertificate 提交证书资料
    /// 官方文档：<https://cloud.tencent.com/document/product/400/49322>
    pub async fn complete_certificate(
        &self,
        request: crate::CompleteCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::CompleteCertificateResponse>> {
        let req = new_sdk_request("CompleteCertificate", request);
        self.execute(req).await
    }

    /// CreateCertificate 购买证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/49427>
    pub async fn create_certificate(
        &self,
        request: crate::CreateCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCertificateResponse>> {
        let req = new_sdk_request("CreateCertificate", request);
        self.execute(req).await
    }

    /// DeleteCertificate 删除证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41675>
    pub async fn delete_certificate(
        &self,
        request: crate::DeleteCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteCertificateResponse>> {
        let req = new_sdk_request("DeleteCertificate", request);
        self.execute(req).await
    }

    /// DeployCertificateInstance 部署证书到云资源实例
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91667>
    ///
    /// 当 `ResourceType` 为 `clb`、`waf`、`apigateway`、`cos`、`lighthouse`、`tke`、`tse`、`tcb`、`mqtt` 时，公共参数 Region 必传。
    pub async fn deploy_certificate_instance(
        &self,
        request: crate::DeployCertificateInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::DeployCertificateInstanceResponse>> {
        let req = new_sdk_request("DeployCertificateInstance", request);
        self.execute(req).await
    }

    /// DeployCertificateRecordRetry 重试部署记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91666>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn deploy_certificate_record_retry(
        &self,
        request: crate::DeployCertificateRecordRetryRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeployCertificateRecordRetry", request);
        self.execute_no_data(req).await
    }

    /// DeployCertificateRecordRollback 回滚部署记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91665>
    pub async fn deploy_certificate_record_rollback(
        &self,
        request: crate::DeployCertificateRecordRollbackRequest,
    ) -> SdkResult<SdkResponse<crate::DeployCertificateRecordRollbackResponse>> {
        let req = new_sdk_request("DeployCertificateRecordRollback", request);
        self.execute(req).await
    }

    /// DescribeCertificate 获取证书信息
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41674>
    pub async fn describe_certificate(
        &self,
        request: crate::DescribeCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCertificateResponse>> {
        let req = new_sdk_request("DescribeCertificate", request);
        self.execute(req).await
    }

    /// DescribeCertificateOperateLogs 获取证书操作日志
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41672>
    pub async fn describe_certificate_operate_logs(
        &self,
        request: crate::DescribeCertificateOperateLogsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCertificateOperateLogsResponse>> {
        let req = new_sdk_request("DescribeCertificateOperateLogs", request);
        self.execute(req).await
    }

    /// DescribeDeployedResources 查询证书关联资源
    /// 官方文档：<https://cloud.tencent.com/document/product/400/62674>
    pub async fn describe_deployed_resources(
        &self,
        request: crate::DescribeDeployedResourcesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDeployedResourcesResponse>> {
        let req = new_sdk_request("DescribeDeployedResources", request);
        self.execute(req).await
    }

    /// DescribeDownloadCertificateUrl 获取证书下载链接
    /// 官方文档：<https://cloud.tencent.com/document/product/400/106083>
    pub async fn describe_download_certificate_url(
        &self,
        request: crate::DescribeDownloadCertificateUrlRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDownloadCertificateUrlResponse>> {
        let req = new_sdk_request("DescribeDownloadCertificateUrl", request);
        self.execute(req).await
    }

    /// DescribeHostClbInstanceList 查询证书可部署的 CLB 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91662>
    pub async fn describe_host_clb_instance_list(
        &self,
        request: crate::DescribeHostClbInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostClbInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostClbInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostCosInstanceList 查询证书可部署的 COS 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91661>
    pub async fn describe_host_cos_instance_list(
        &self,
        request: crate::DescribeHostCosInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostCosInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostCosInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostDeployRecord 查询证书部署记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91659>
    pub async fn describe_host_deploy_record(
        &self,
        request: crate::DescribeHostDeployRecordRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostDeployRecordResponse>> {
        let req = new_sdk_request("DescribeHostDeployRecord", request);
        self.execute(req).await
    }

    /// DescribeHostDeployRecordDetail 查询证书部署记录详情
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91658>
    pub async fn describe_host_deploy_record_detail(
        &self,
        request: crate::DescribeHostDeployRecordDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostDeployRecordDetailResponse>> {
        let req = new_sdk_request("DescribeHostDeployRecordDetail", request);
        self.execute(req).await
    }

    /// DescribeHostLighthouseInstanceList 查询证书可部署的 Lighthouse 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91657>
    pub async fn describe_host_lighthouse_instance_list(
        &self,
        request: crate::DescribeHostLighthouseInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostLighthouseInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostLighthouseInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostUpdateRecord 查询证书更新记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91653>
    pub async fn describe_host_update_record(
        &self,
        request: crate::DescribeHostUpdateRecordRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostUpdateRecordResponse>> {
        let req = new_sdk_request("DescribeHostUpdateRecord", request);
        self.execute(req).await
    }

    /// DescribeHostUploadUpdateRecord 查询上传证书更新记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/120057>
    pub async fn describe_host_upload_update_record(
        &self,
        request: crate::DescribeHostUploadUpdateRecordRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostUploadUpdateRecordResponse>> {
        let req = new_sdk_request("DescribeHostUploadUpdateRecord", request);
        self.execute(req).await
    }

    /// DescribeHostUpdateRecordDetail 查询证书更新记录详情
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91652>
    pub async fn describe_host_update_record_detail(
        &self,
        request: crate::DescribeHostUpdateRecordDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostUpdateRecordDetailResponse>> {
        let req = new_sdk_request("DescribeHostUpdateRecordDetail", request);
        self.execute(req).await
    }

    /// DownloadCertificate 下载证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41670>
    pub async fn download_certificate(
        &self,
        request: crate::DownloadCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::DownloadCertificateResponse>> {
        let req = new_sdk_request("DownloadCertificate", request);
        self.execute(req).await
    }

    /// ModifyCertificateAlias 修改证书备注
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41669>
    pub async fn modify_certificate_alias(
        &self,
        request: crate::ModifyCertificateAliasRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyCertificateAliasResponse>> {
        let req = new_sdk_request("ModifyCertificateAlias", request);
        self.execute(req).await
    }

    /// ModifyCertificateProject 修改证书所属项目
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41668>
    pub async fn modify_certificate_project(
        &self,
        request: crate::ModifyCertificateProjectRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyCertificateProjectResponse>> {
        let req = new_sdk_request("ModifyCertificateProject", request);
        self.execute(req).await
    }

    /// ModifyCertificateResubmit 证书重新提交
    /// 官方文档：<https://cloud.tencent.com/document/product/400/98527>
    pub async fn modify_certificate_resubmit(
        &self,
        request: crate::ModifyCertificateResubmitRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyCertificateResubmitResponse>> {
        let req = new_sdk_request("ModifyCertificateResubmit", request);
        self.execute(req).await
    }

    /// ModifyCertificatesExpiringNotificationSwitch 修改证书到期通知开关
    /// 官方文档：<https://cloud.tencent.com/document/product/400/82277>
    pub async fn modify_certificates_expiring_notification_switch(
        &self,
        request: crate::ModifyCertificatesExpiringNotificationSwitchRequest,
    ) -> SdkResult<SdkResponse<crate::ModifyCertificatesExpiringNotificationSwitchResponse>> {
        let req = new_sdk_request("ModifyCertificatesExpiringNotificationSwitch", request);
        self.execute(req).await
    }

    /// ReplaceCertificate 重颁发证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41667>
    pub async fn replace_certificate(
        &self,
        request: crate::ReplaceCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::ReplaceCertificateResponse>> {
        let req = new_sdk_request("ReplaceCertificate", request);
        self.execute(req).await
    }

    /// RevokeCertificate 吊销证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/49426>
    pub async fn revoke_certificate(
        &self,
        request: crate::RevokeCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::RevokeCertificateResponse>> {
        let req = new_sdk_request("RevokeCertificate", request);
        self.execute(req).await
    }

    /// SubmitCertificateInformation 提交证书资料
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41666>
    pub async fn submit_certificate_information(
        &self,
        request: crate::SubmitCertificateInformationRequest,
    ) -> SdkResult<SdkResponse<crate::SubmitCertificateInformationResponse>> {
        let req = new_sdk_request("SubmitCertificateInformation", request);
        self.execute(req).await
    }

    /// UpdateCertificateInstance 一键更新证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91649>
    pub async fn update_certificate_instance(
        &self,
        request: crate::UpdateCertificateInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::UpdateCertificateInstanceResponse>> {
        let req = new_sdk_request("UpdateCertificateInstance", request);
        self.execute(req).await
    }

    /// UploadUpdateCertificateInstance 上传证书并一键更新
    /// 官方文档：<https://cloud.tencent.com/document/product/400/119791>
    pub async fn upload_update_certificate_instance(
        &self,
        request: crate::UploadUpdateCertificateInstanceRequest,
    ) -> SdkResult<SdkResponse<crate::UploadUpdateCertificateInstanceResponse>> {
        let req = new_sdk_request("UploadUpdateCertificateInstance", request);
        self.execute(req).await
    }

    /// UpdateCertificateRecordRetry 重试更新记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91648>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn update_certificate_record_retry(
        &self,
        request: crate::UpdateCertificateRecordRetryRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UpdateCertificateRecordRetry", request);
        self.execute_no_data(req).await
    }

    /// UploadUpdateCertificateRecordRetry 重试上传更新记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/120055>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn upload_update_certificate_record_retry(
        &self,
        request: crate::UploadUpdateCertificateRecordRetryRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UploadUpdateCertificateRecordRetry", request);
        self.execute_no_data(req).await
    }

    /// UpdateCertificateRecordRollback 回滚更新记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91647>
    pub async fn update_certificate_record_rollback(
        &self,
        request: crate::UpdateCertificateRecordRollbackRequest,
    ) -> SdkResult<SdkResponse<crate::UpdateCertificateRecordRollbackResponse>> {
        let req = new_sdk_request("UpdateCertificateRecordRollback", request);
        self.execute(req).await
    }

    /// UploadUpdateCertificateRecordRollback 回滚上传更新记录
    /// 官方文档：<https://cloud.tencent.com/document/product/400/120054>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn upload_update_certificate_record_rollback(
        &self,
        request: crate::UploadUpdateCertificateRecordRollbackRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("UploadUpdateCertificateRecordRollback", request);
        self.execute_no_data(req).await
    }

    /// UploadConfirmLetter 上传确认函
    /// 官方文档：<https://cloud.tencent.com/document/product/400/49425>
    pub async fn upload_confirm_letter(
        &self,
        request: crate::UploadConfirmLetterRequest,
    ) -> SdkResult<SdkResponse<crate::UploadConfirmLetterResponse>> {
        let req = new_sdk_request("UploadConfirmLetter", request);
        self.execute(req).await
    }

    /// UploadRevokeLetter 上传吊销确认函
    /// 官方文档：<https://cloud.tencent.com/document/product/400/49424>
    pub async fn upload_revoke_letter(
        &self,
        request: crate::UploadRevokeLetterRequest,
    ) -> SdkResult<SdkResponse<crate::UploadRevokeLetterResponse>> {
        let req = new_sdk_request("UploadRevokeLetter", request);
        self.execute(req).await
    }

    /// CertificateInfoSubmit 提交付费证书资料
    /// 官方文档：<https://cloud.tencent.com/document/product/400/116033>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn certificate_info_submit(
        &self,
        request: crate::CertificateInfoSubmitRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CertificateInfoSubmit", request);
        self.execute_no_data(req).await
    }

    /// CertificateOrderSubmit 提交付费证书订单
    /// 官方文档：<https://cloud.tencent.com/document/product/400/116032>
    pub async fn certificate_order_submit(
        &self,
        request: crate::CertificateOrderSubmitRequest,
    ) -> SdkResult<SdkResponse<crate::CertificateOrderSubmitResponse>> {
        let req = new_sdk_request("CertificateOrderSubmit", request);
        self.execute(req).await
    }

    /// CheckCertificateChain 检查证书链
    /// 官方文档：<https://cloud.tencent.com/document/product/400/49323>
    pub async fn check_certificate_chain(
        &self,
        request: crate::CheckCertificateChainRequest,
    ) -> SdkResult<SdkResponse<crate::CheckCertificateChainResponse>> {
        let req = new_sdk_request("CheckCertificateChain", request);
        self.execute(req).await
    }

    /// CreateCertificateBindResourceSyncTask 创建证书关联云资源异步任务
    /// 官方文档：<https://cloud.tencent.com/document/product/400/97759>
    pub async fn create_certificate_bind_resource_sync_task(
        &self,
        request: crate::CreateCertificateBindResourceSyncTaskRequest,
    ) -> SdkResult<SdkResponse<crate::CreateCertificateBindResourceSyncTaskResponse>> {
        let req = new_sdk_request("CreateCertificateBindResourceSyncTask", request);
        self.execute(req).await
    }

    /// DeleteCertificates 批量删除证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/107800>
    pub async fn delete_certificates(
        &self,
        request: crate::DeleteCertificatesRequest,
    ) -> SdkResult<SdkResponse<crate::DeleteCertificatesResponse>> {
        let req = new_sdk_request("DeleteCertificates", request);
        self.execute(req).await
    }

    /// DescribeCertificateBindResourceTaskDetail 查询证书关联云资源任务详情
    /// 官方文档：<https://cloud.tencent.com/document/product/400/97758>
    pub async fn describe_certificate_bind_resource_task_detail(
        &self,
        request: crate::DescribeCertificateBindResourceTaskDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCertificateBindResourceTaskDetailResponse>> {
        let req = new_sdk_request("DescribeCertificateBindResourceTaskDetail", request);
        self.execute(req).await
    }

    /// DescribeCertificateBindResourceTaskResult 查询证书关联云资源任务结果
    /// 官方文档：<https://cloud.tencent.com/document/product/400/97757>
    pub async fn describe_certificate_bind_resource_task_result(
        &self,
        request: crate::DescribeCertificateBindResourceTaskResultRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCertificateBindResourceTaskResultResponse>> {
        let req = new_sdk_request("DescribeCertificateBindResourceTaskResult", request);
        self.execute(req).await
    }

    /// DescribeDeleteCertificatesTaskResult 查询批量删除证书任务结果
    /// 官方文档：<https://cloud.tencent.com/document/product/400/105464>
    pub async fn describe_delete_certificates_task_result(
        &self,
        request: crate::DescribeDeleteCertificatesTaskResultRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeDeleteCertificatesTaskResultResponse>> {
        let req = new_sdk_request("DescribeDeleteCertificatesTaskResult", request);
        self.execute(req).await
    }

    /// DescribeCertificateDetail 获取证书详情
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41673>
    pub async fn describe_certificate_detail(
        &self,
        request: crate::DescribeCertificateDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCertificateDetailResponse>> {
        let req = new_sdk_request("DescribeCertificateDetail", request);
        self.execute(req).await
    }

    /// DescribeCertificates 获取证书列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41671>
    pub async fn describe_certificates(
        &self,
        request: crate::DescribeCertificatesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeCertificatesResponse>> {
        let req = new_sdk_request("DescribeCertificates", request);
        self.execute(req).await
    }

    /// DescribeHostApiGatewayInstanceList 查询证书可部署的 API 网关实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91664>
    pub async fn describe_host_api_gateway_instance_list(
        &self,
        request: crate::DescribeHostApiGatewayInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostApiGatewayInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostApiGatewayInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostCdnInstanceList 查询证书可部署的 CDN 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91663>
    pub async fn describe_host_cdn_instance_list(
        &self,
        request: crate::DescribeHostCdnInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostCdnInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostCdnInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostDdosInstanceList 查询证书可部署的 DDoS 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91660>
    pub async fn describe_host_ddos_instance_list(
        &self,
        request: crate::DescribeHostDdosInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostDdosInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostDdosInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostLiveInstanceList 查询证书可部署的直播实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91656>
    pub async fn describe_host_live_instance_list(
        &self,
        request: crate::DescribeHostLiveInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostLiveInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostLiveInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostTeoInstanceList 查询证书可部署的 TEO 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91655>
    pub async fn describe_host_teo_instance_list(
        &self,
        request: crate::DescribeHostTeoInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostTeoInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostTeoInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostTkeInstanceList 查询证书可部署的 TKE 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91654>
    pub async fn describe_host_tke_instance_list(
        &self,
        request: crate::DescribeHostTkeInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostTkeInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostTkeInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostVodInstanceList 查询证书可部署的 VOD 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91651>
    pub async fn describe_host_vod_instance_list(
        &self,
        request: crate::DescribeHostVodInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostVodInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostVodInstanceList", request);
        self.execute(req).await
    }

    /// DescribeHostWafInstanceList 查询证书可部署的 WAF 实例列表
    /// 官方文档：<https://cloud.tencent.com/document/product/400/91650>
    pub async fn describe_host_waf_instance_list(
        &self,
        request: crate::DescribeHostWafInstanceListRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostWafInstanceListResponse>> {
        let req = new_sdk_request("DescribeHostWafInstanceList", request);
        self.execute(req).await
    }

    /// UploadCertificate 上传证书
    /// 官方文档：<https://cloud.tencent.com/document/product/400/41665>
    pub async fn upload_certificate(
        &self,
        request: crate::UploadCertificateRequest,
    ) -> SdkResult<SdkResponse<crate::UploadCertificateResponse>> {
        let req = new_sdk_request("UploadCertificate", request);
        self.execute(req).await
    }

    /// DescribeHostUploadUpdateRecordDetail 查询上传证书更新记录详情
    /// 官方文档：<https://cloud.tencent.com/document/product/400/120056>
    pub async fn describe_host_upload_update_record_detail(
        &self,
        request: crate::DescribeHostUploadUpdateRecordDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeHostUploadUpdateRecordDetailResponse>> {
        let req = new_sdk_request("DescribeHostUploadUpdateRecordDetail", request);
        self.execute(req).await
    }

    /// CheckCertificateExist 检查证书是否存在
    /// 官方文档：<https://cloud.tencent.com/document/product/400/115917>
    pub async fn check_certificate_exist(
        &self,
        request: crate::CheckCertificateExistRequest,
    ) -> SdkResult<SdkResponse<crate::CheckCertificateExistResponse>> {
        let req = new_sdk_request("CheckCertificateExist", request);
        self.execute(req).await
    }
}
