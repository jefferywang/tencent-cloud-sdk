//! 边缘推理相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateInferenceAPIToken 创建推理 API Token，用于访问推理服务时进行鉴权，Token 内容仅在创建时返回一次，每个站点最多创建 100 个。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134321>
    pub async fn create_inference_api_token(
        &self,
        request: crate::CreateInferenceAPITokenRequest,
    ) -> SdkResult<SdkResponse<crate::CreateInferenceAPITokenResponse>> {
        let req = new_sdk_request("CreateInferenceAPIToken", request);
        self.execute(req).await
    }

    /// CreateInferenceDomain 创建推理服务域名，用于通过自定义域名访问推理服务，一个推理服务下最多支持创建 5 个自定义域名。
    /// 创建成功后，还需完成以下步骤，域名才能正常对外提供访问： 1. 校验域名 CNAME 配置状态，请参考
    /// [CheckCnameStatus](https://cloud.tencent.com/document/api/1552/94491) 接口； 2. 验证归属权，请参考
    /// [VerifyOwnership](https://cloud.tencent.com/document/api/1552/98879) 接口； 3. 配置域名证书，请参考
    /// [ModifyHostsCertificate](https://cloud.tencent.com/document/api/1552/80764) 接口。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/138824>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn create_inference_domain(
        &self,
        request: crate::CreateInferenceDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("CreateInferenceDomain", request);
        self.execute_no_data(req).await
    }

    /// CreateInferenceService 创建推理服务，支持设置服务名称、监听端口、容器镜像配置和资源配置，创建成功后提供推理访问地址。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134320>
    pub async fn create_inference_service(
        &self,
        request: crate::CreateInferenceServiceRequest,
    ) -> SdkResult<SdkResponse<crate::CreateInferenceServiceResponse>> {
        let req = new_sdk_request("CreateInferenceService", request);
        self.execute(req).await
    }

    /// DeleteInferenceAPIToken 删除推理 API Token，删除后该 Token 立即失效，使用其访问推理服务的请求将无法通过鉴权。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134319>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_inference_api_token(
        &self,
        request: crate::DeleteInferenceAPITokenRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteInferenceAPIToken", request);
        self.execute_no_data(req).await
    }

    /// DescribeInferenceAPITokens 查询推理 API Token 列表，返回 Token 的 ID、名称、内容和创建时间，支持分页查询。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134318>
    pub async fn describe_inference_api_tokens(
        &self,
        request: crate::DescribeInferenceAPITokensRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInferenceAPITokensResponse>> {
        let req = new_sdk_request("DescribeInferenceAPITokens", request);
        self.execute(req).await
    }

    /// DescribeInferenceDomains 查询推理服务域名列表，返回域名的Cname地址、归属权验证和证书等相关信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/138823>
    pub async fn describe_inference_domains(
        &self,
        request: crate::DescribeInferenceDomainsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInferenceDomainsResponse>> {
        let req = new_sdk_request("DescribeInferenceDomains", request);
        self.execute(req).await
    }

    /// DescribeInferenceHardwareSpecifications 查询推理硬件规格列表，返回各规格的 CPU、内存、GPU 和显存等配置，创建服务时可从中选择所需规格。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134317>
    pub async fn describe_inference_hardware_specifications(
        &self,
        request: crate::DescribeInferenceHardwareSpecificationsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInferenceHardwareSpecificationsResponse>> {
        let req = new_sdk_request("DescribeInferenceHardwareSpecifications", request);
        self.execute(req).await
    }

    /// DescribeInferenceServiceDeploymentLogs 查询推理服务指定一次部署的日志，返回日志内容和产生时间，支持按时间范围检索、分页和排序。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134316>
    pub async fn describe_inference_service_deployment_logs(
        &self,
        request: crate::DescribeInferenceServiceDeploymentLogsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInferenceServiceDeploymentLogsResponse>> {
        let req = new_sdk_request("DescribeInferenceServiceDeploymentLogs", request);
        self.execute(req).await
    }

    /// DescribeInferenceServiceDeploymentRecords 查询推理服务部署历史列表，返回每次部署的操作类型、状态、耗时、配置快照和是否为当前生效配置，支持分页和排序。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134315>
    pub async fn describe_inference_service_deployment_records(
        &self,
        request: crate::DescribeInferenceServiceDeploymentRecordsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInferenceServiceDeploymentRecordsResponse>> {
        let req = new_sdk_request("DescribeInferenceServiceDeploymentRecords", request);
        self.execute(req).await
    }

    /// DescribeInferenceServiceMonitorData 查询推理服务监控数据，支持 CPU、内存、GPU、显存使用率和实例数量等指标，可指定时间范围和聚合粒度，最多查询最近
    /// 30 天的数据。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134314>
    pub async fn describe_inference_service_monitor_data(
        &self,
        request: crate::DescribeInferenceServiceMonitorDataRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInferenceServiceMonitorDataResponse>> {
        let req = new_sdk_request("DescribeInferenceServiceMonitorData", request);
        self.execute(req).await
    }

    /// DescribeInferenceServices 查询推理服务列表，支持按服务名称、服务 ID、状态过滤，返回服务的配置、运行状态、实例数和推理访问地址等信息。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134313>
    pub async fn describe_inference_services(
        &self,
        request: crate::DescribeInferenceServicesRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeInferenceServicesResponse>> {
        let req = new_sdk_request("DescribeInferenceServices", request);
        self.execute(req).await
    }

    /// ModifyInferenceService 修改推理服务，支持更新监听端口、请求路径、容器镜像、资源配置和描述信息，仅传入的参数会被修改，未传入的参数保持不变。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134312>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_inference_service(
        &self,
        request: crate::ModifyInferenceServiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyInferenceService", request);
        self.execute_no_data(req).await
    }

    /// OperateInferenceDomain 操作推理服务域名，支持停止、启用和删除推理服务域名，删除后的资源不可恢复。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/138822>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn operate_inference_domain(
        &self,
        request: crate::OperateInferenceDomainRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("OperateInferenceDomain", request);
        self.execute_no_data(req).await
    }

    /// OperateInferenceService 操作推理服务，支持停止、启动和删除推理服务，删除后资源不可恢复。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/134311>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn operate_inference_service(
        &self,
        request: crate::OperateInferenceServiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("OperateInferenceService", request);
        self.execute_no_data(req).await
    }
}
