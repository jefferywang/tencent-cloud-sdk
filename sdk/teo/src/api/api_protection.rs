//! API 防护相关接口
//!
//! 官方概览：<https://cloud.tencent.com/document/product/1552/80731>

use tencent_cloud_common::{SdkResponse, SdkResult};

use crate::{Client, new_sdk_request};

impl Client {
    /// CreateSecurityAPIResource 用于创建 API 资源。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122125>
    pub async fn create_security_api_resource(
        &self,
        request: crate::CreateSecurityAPIResourceRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSecurityAPIResourceResponse>> {
        let req = new_sdk_request("CreateSecurityAPIResource", request);
        self.execute(req).await
    }

    /// CreateSecurityAPIService 用于创建 API 服务。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122124>
    pub async fn create_security_api_service(
        &self,
        request: crate::CreateSecurityAPIServiceRequest,
    ) -> SdkResult<SdkResponse<crate::CreateSecurityAPIServiceResponse>> {
        let req = new_sdk_request("CreateSecurityAPIService", request);
        self.execute(req).await
    }

    /// DeleteSecurityAPIResource 用于删除 API 资源。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122123>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_security_api_resource(
        &self,
        request: crate::DeleteSecurityAPIResourceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSecurityAPIResource", request);
        self.execute_no_data(req).await
    }

    /// DeleteSecurityAPIService 用于删除 API 服务。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122122>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn delete_security_api_service(
        &self,
        request: crate::DeleteSecurityAPIServiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("DeleteSecurityAPIService", request);
        self.execute_no_data(req).await
    }

    /// DescribeSecurityAPIResource 查询站点下的 API 资源。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122121>
    pub async fn describe_security_api_resource(
        &self,
        request: crate::DescribeSecurityAPIResourceRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityAPIResourceResponse>> {
        let req = new_sdk_request("DescribeSecurityAPIResource", request);
        self.execute(req).await
    }

    /// DescribeSecurityAPIService 查询站点下的 API 服务。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122120>
    pub async fn describe_security_api_service(
        &self,
        request: crate::DescribeSecurityAPIServiceRequest,
    ) -> SdkResult<SdkResponse<crate::DescribeSecurityAPIServiceResponse>> {
        let req = new_sdk_request("DescribeSecurityAPIService", request);
        self.execute(req).await
    }

    /// ModifySecurityAPIResource 该接口用于修改 API 资源。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122119>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_security_api_resource(
        &self,
        request: crate::ModifySecurityAPIResourceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySecurityAPIResource", request);
        self.execute_no_data(req).await
    }

    /// ModifySecurityAPIService 该接口用于修改 API 服务。
    /// 官方文档：<https://cloud.tencent.com/document/product/1552/122118>
    ///
    /// 本接口无业务返回字段，成功时仅携带 `RequestId`。
    pub async fn modify_security_api_service(
        &self,
        request: crate::ModifySecurityAPIServiceRequest,
    ) -> SdkResult<SdkResponse<()>> {
        let req = new_sdk_request("ModifySecurityAPIService", request);
        self.execute_no_data(req).await
    }
}
