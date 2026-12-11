use tencent_cloud_common::{EmptyData, SdkResponse, SdkResult};

use crate::{
    AssumeRoleRequest, AssumeRoleResponse, AssumeRoleWithSAMLRequest, AssumeRoleWithSAMLResponse,
    AssumeRoleWithWebIdentityRequest, AssumeRoleWithWebIdentityResponse, Client,
    GetCallerIdentityResponse, GetFederationTokenRequest, GetFederationTokenResponse,
    GetSessionTokenRequest, GetSessionTokenResponse, QueryApiKeyRequest, QueryApiKeyResponse,
    new_sdk_request,
};

impl Client {
    /// 获取当前调用者的身份信息
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1312/66098>
    pub async fn get_caller_identity(&self) -> SdkResult<SdkResponse<GetCallerIdentityResponse>> {
        let req = new_sdk_request("GetCallerIdentity", EmptyData::default());
        self.execute(req).await
    }

    /// 拉取 API 密钥列表
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1312/48194>
    pub async fn query_api_key(
        &self,
        request: QueryApiKeyRequest,
    ) -> SdkResult<SdkResponse<QueryApiKeyResponse>> {
        let req = new_sdk_request("QueryApiKey", request);
        self.execute(req).await
    }

    /// 获取联合身份临时访问凭证
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1312/48195>
    pub async fn get_federation_token(
        &self,
        request: GetFederationTokenRequest,
    ) -> SdkResult<SdkResponse<GetFederationTokenResponse>> {
        let req = new_sdk_request("GetFederationToken", request);
        self.execute(req).await
    }

    /// 根据 SAML 断言申请角色临时访问凭证
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1312/48196>
    pub async fn assume_role_with_saml(
        &self,
        request: AssumeRoleWithSAMLRequest,
    ) -> SdkResult<SdkResponse<AssumeRoleWithSAMLResponse>> {
        let mut req = new_sdk_request("AssumeRoleWithSAML", request);
        req.skip_sign = true;
        self.execute(req).await
    }

    /// 申请扮演角色临时访问凭证
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1312/48197>
    pub async fn assume_role(
        &self,
        request: AssumeRoleRequest,
    ) -> SdkResult<SdkResponse<AssumeRoleResponse>> {
        let req = new_sdk_request("AssumeRole", request);
        self.execute(req).await
    }

    /// 获取 MFA 临时证书
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1312/117839>
    pub async fn get_session_token(
        &self,
        request: GetSessionTokenRequest,
    ) -> SdkResult<SdkResponse<GetSessionTokenResponse>> {
        let req = new_sdk_request("GetSessionToken", request);
        self.execute(req).await
    }

    /// 申请 OIDC 角色临时访问凭证
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/1312/73070>
    pub async fn assume_role_with_web_identity(
        &self,
        request: AssumeRoleWithWebIdentityRequest,
    ) -> SdkResult<SdkResponse<AssumeRoleWithWebIdentityResponse>> {
        let mut req = new_sdk_request("AssumeRoleWithWebIdentity", request);
        req.skip_sign = true;
        self.execute(req).await
    }
}
