//! 网络应用、Agent 可观测与 OpenClaw 相关接口。

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// 创建网络应用（CreateNetworkApplication）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129006>
    pub async fn create_network_application(
        &self,
        request: crate::CreateNetworkApplicationRequest,
    ) -> SdkResult<SdkResponse<crate::CreateNetworkApplicationResponse>> {
        let req = new_sdk_request("CreateNetworkApplication", request);
        self.execute(req).await
    }

    /// 删除网络应用（DeleteNetworkApplication）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129005>
    pub async fn delete_network_application(
        &self,
        request: crate::DeleteNetworkApplicationRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteNetworkApplication", request);
        self.execute_no_data(req).await
    }

    /// 修改网络应用（ModifyNetworkApplication）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129002>
    pub async fn modify_network_application(
        &self,
        request: crate::ModifyNetworkApplicationRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyNetworkApplication", request);
        self.execute_no_data(req).await
    }

    /// 获取网络应用列表（DescribeNetworkApplications）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129003>
    pub async fn describe_network_applications(
        &self,
        request: crate::DescribeNetworkApplicationsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeNetworkApplicationsResponse>> {
        let req = new_sdk_request("DescribeNetworkApplications", request);
        self.execute(req).await
    }

    /// 获取网络应用详情（DescribeNetworkApplicationDetail）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129004>
    pub async fn describe_network_application_detail(
        &self,
        request: crate::DescribeNetworkApplicationDetailRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeNetworkApplicationDetailResponse>> {
        let req = new_sdk_request("DescribeNetworkApplicationDetail", request);
        self.execute(req).await
    }

    /// 创建 Agent 应用（CreateAgentApplication）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134210>
    pub async fn create_agent_application(
        &self,
        request: crate::CreateAgentApplicationRequest,
    ) -> SdkResult<SdkResponse<crate::CreateAgentApplicationResponse>> {
        let req = new_sdk_request("CreateAgentApplication", request);
        self.execute(req).await
    }

    /// 删除 Agent 应用（DeleteAgentApplication）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134209>
    pub async fn delete_agent_application(
        &self,
        request: crate::DeleteAgentApplicationRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteAgentApplication", request);
        self.execute_no_data(req).await
    }

    /// 修改 Agent 应用（ModifyAgentApplication）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134207>
    pub async fn modify_agent_application(
        &self,
        request: crate::ModifyAgentApplicationRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyAgentApplication", request);
        self.execute_no_data(req).await
    }

    /// 获取 Agent 应用列表（DescribeAgentApplications）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/134208>
    pub async fn describe_agent_applications(
        &self,
        request: crate::DescribeAgentApplicationsRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeAgentApplicationsResponse>> {
        let req = new_sdk_request("DescribeAgentApplications", request);
        self.execute(req).await
    }

    /// 创建 API Key（CreateApiKey）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/141907>
    pub async fn create_api_key(
        &self,
        request: crate::CreateApiKeyRequest,
    ) -> SdkResult<SdkResponse<crate::CreateApiKeyResponse>> {
        let req = new_sdk_request("CreateApiKey", request);
        self.execute(req).await
    }

    /// 删除 API Key（DeleteApiKey）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/141906>
    pub async fn delete_api_key(
        &self,
        request: crate::DeleteApiKeyRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteApiKey", request);
        self.execute_no_data(req).await
    }

    /// 修改 API Key 状态（ModifyApiKeyStatus）。
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/141903>
    pub async fn modify_api_key_status(
        &self,
        request: crate::ModifyApiKeyStatusRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifyApiKeyStatus", request);
        self.execute_no_data(req).await
    }

    /// 获取 API Key 信息（DescribeApiKey）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/141905>
    pub async fn describe_api_key(
        &self,
        request: crate::DescribeApiKeyRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeApiKeyResponse>> {
        let req = new_sdk_request("DescribeApiKey", request);
        self.execute(req).await
    }

    /// 获取 API Key 信息列表（DescribeApiKeys）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/141904>
    pub async fn describe_api_keys(
        &self,
        request: crate::DescribeApiKeysRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeApiKeysResponse>> {
        let req = new_sdk_request("DescribeApiKeys", request);
        self.execute(req).await
    }

    /// 创建 OpenClaw 依赖的资源与索引（OpenClawService）。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/129456>
    pub async fn open_claw_service(
        &self,
        request: crate::OpenClawServiceRequest,
    ) -> SdkResult<SdkResponse<crate::OpenClawServiceResponse>> {
        let req = new_sdk_request("OpenClawService", request);
        self.execute(req).await
    }
}
