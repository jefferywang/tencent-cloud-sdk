use bon::bon;
use serde::{Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    ClientProfile, CloudApiClient, CloudApiConnect, Credential, CredentialHandle, HttpClient,
    HttpProfile, IntoCredentialHandle, Region, RegionBinding, SdkRequest, SdkResponse, SdkResult,
    get_sdk_client_name,
};

/// 云点播（VOD）API 客户端。
///
/// # Region 说明
///
/// 云点播多数接口的公共参数 `Region` 为可选；`ApplyUpload`、`CommitUpload` 等接口文档将 `Region` 标为必填。
/// 本 SDK 默认不注入 Region：
///
/// - [`crate::VodClient::new`]：就近接入 `vod.tencentcloudapi.com`，请求不带 Region
/// - [`crate::VodClient::new_with_region`]：锁定地域节点，并在每次请求注入该 Region
/// - [`crate::VodClient::new_with_endpoint`]：自定义接入域名
/// - [`crate::VodClient::builder`]：可分别自定义业务 Region 与 endpoint
///
/// 调用文档将 `Region` 标为必填的接口时，请使用 [`crate::VodClient::new_with_region`] 或在 builder 中设置 `region`。
///
/// # Examples
///
/// ```no_run
/// use tencent_cloud_vod::{VodClient, Credential, DescribeMediaInfosRequest};
///
/// # async fn demo() -> tencent_cloud_vod::SdkResult<()> {
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
/// let client = VodClient::new(credential)?;
/// let resp = client
///     .describe_media_infos(
///         DescribeMediaInfosRequest::builder()
///             .file_ids(vec!["5285485487985271487".to_string()])
///             .build(),
///     )
///     .await?;
/// println!("media_count={}", resp.media_info_set.len());
/// # Ok(())
/// # }
/// ```
///
/// # 凭证热更新
///
/// [`Clone`] 后的客户端共享同一凭证槽。跨客户端共享时，先取出 handle 再注入：
///
/// ```
/// use tencent_cloud_vod::{VodClient, Credential};
///
/// # fn demo() -> tencent_cloud_vod::SdkResult<()> {
/// let client = VodClient::new(Credential::new("AKIDxxx", "xxx"))?;
/// let handle = client.credential_handle().expect("handle");
/// let shared = VodClient::builder().credential_handle(handle).build()?;
/// client.set_credential(Credential::new("AKIDnew", "new"))?;
/// // `shared` 的后续请求也会使用新凭证
/// # let _ = shared;
/// # Ok(())
/// # }
/// ```
///
/// 完整说明见 [`CredentialHandle`](tencent_cloud_common::CredentialHandle)。
/// 推荐使用 [`crate::VodClient`]；`Client` 是同一类型的原名称。
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: CloudApiClient,
    pub(crate) region: Option<Region>,
}

#[bon]
impl Client {
    /// 使用 Builder 模式构造 VOD 客户端。
    ///
    /// 支持自定义 `endpoint`（如内网域名或测试地址）与注入自定义 [`HttpClient`]。
    /// 未注入时复用进程内共享 HTTP 客户端。注入自定义客户端时不要再设置 [`HttpProfile::proxy`]，代理应配在该客户端上。
    ///
    /// - `region`：写入每次请求的 `X-TC-Region`（可选）
    /// - `endpoint_region`：仅影响接入域名；为 `None` 时使用就近节点
    /// - 地域熔断备用地址通过 [`ClientProfile::backup_endpoint`] 配置
    /// - API 网关地址通过 [`HttpProfile::apigw_endpoint`] 配置
    ///
    /// `credential` 接受 [`Credential`]（创建独立句柄）或已有 [`CredentialHandle`]（共享热更新）。
    /// 共享场景也可调用 [`ClientBuilder::credential_handle`]。
    #[builder]
    pub fn builder(
        #[builder(with = |credential: impl IntoCredentialHandle| credential.into_credential_handle())]
        credential: CredentialHandle,
        region: Option<Region>,
        endpoint_region: Option<Region>,
        #[builder(into)] endpoint: Option<String>,
        http_client: Option<HttpClient>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        let endpoint_region = endpoint_region.or_else(|| region.clone());
        let endpoint = endpoint.unwrap_or_else(|| crate::domain::get_domain(&endpoint_region));
        let inner = CloudApiClient::connect(CloudApiConnect {
            service: crate::SERVICE_NAME,
            client_name: get_sdk_client_name!(),
            credential: Some(credential),
            business_region: region.clone(),
            endpoint_region,
            endpoint: Some(endpoint),
            http_client,
            client_profile,
            http_profile,
            region_binding: RegionBinding::FillIfMissing,
        })?;

        Ok(Self { inner, region })
    }

    /// 通过 AK/SK 创建客户端，**服务节点使用就近接入**（`vod.tencentcloudapi.com`）。
    pub fn new(credential: Credential) -> SdkResult<Self> {
        Self::builder().credential(credential).build()
    }

    /// 通过 AK/SK 和区域创建客户端，**服务节点跟随 region**，并注入请求 Region。
    pub fn new_with_region(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .build()
    }

    /// 创建客户端，可自定义 region / profile。
    pub fn new_with_params(
        credential: Credential,
        region: Option<Region>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .maybe_region(region)
            .maybe_client_profile(client_profile)
            .maybe_http_profile(http_profile)
            .build()
    }

    /// 使用自定义接入域名创建客户端（如内网域名）。
    ///
    /// 默认不注入 Region；需要同时锁定地域时请使用 [`crate::VodClient::builder`]。
    pub fn new_with_endpoint(
        credential: Credential,
        endpoint: impl Into<String>,
    ) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .endpoint(endpoint)
            .build()
    }

    /// 返回客户端绑定的业务 [`Region`]（若有）。
    pub fn region(&self) -> Option<&Region> {
        self.region.as_ref()
    }

    /// 热更新客户端凭证；共享同一 [`CredentialHandle`] 的客户端会同步生效。
    ///
    /// 不需要 `&mut self`。适合刷新 STS 临时密钥。详见 [`crate::VodClient`] 的凭证热更新说明。
    pub fn set_credential(&self, credential: Credential) -> SdkResult<()> {
        self.inner.set_credential(credential)
    }

    /// 获取共享凭证句柄的克隆。
    ///
    /// 把返回值交给另一个客户端的 `credential_handle(...)` 后，两边共用同一凭证槽。
    pub fn credential_handle(&self) -> Option<CredentialHandle> {
        self.inner.credential_handle()
    }

    /// 执行 VOD 请求并解包业务数据。
    pub(crate) async fn execute<T, R>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        self.inner.execute(req).await
    }

    /// 执行无业务返回字段的 VOD 请求。
    ///
    /// 成功时仅保留 `RequestId`，对外返回 [`SdkResponse<()>`]。
    pub(crate) async fn execute_no_data<T>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<()>>
    where
        T: Serialize + Send,
    {
        self.inner.execute_no_data(req).await
    }
}

/// 将业务 region 写入请求（供单测使用）。
#[cfg(test)]
pub(crate) use tencent_cloud_common::bind_request_region;

impl<S: client_builder::State> ClientBuilder<S> {
    /// 注入已有 [`CredentialHandle`]，便于多个客户端共享热更新。
    ///
    /// 与 [`credential`](Self::credential) 写入同一个槽。传入 handle 后，
    /// 对该客户端或其他共享方调用 [`crate::VodClient::set_credential`]，所有共享方都会看到新凭证。
    pub fn credential_handle(
        self,
        handle: CredentialHandle,
    ) -> ClientBuilder<client_builder::SetCredential<S>>
    where
        S::Credential: client_builder::IsUnset,
    {
        self.credential(handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_accepts_profile_backup_and_apigw_endpoint() {
        Client::builder()
            .credential(Credential::new("id", "key"))
            .client_profile(
                ClientProfile::builder()
                    .backup_endpoint("ap-beijing.tencentcloudapi.com")
                    .build(),
            )
            .http_profile(
                HttpProfile::builder()
                    .apigw_endpoint("vod.apigateway.example.com")
                    .build(),
            )
            .build()
            .expect("valid backup / apigw endpoints should build");

        let err = Client::builder()
            .credential(Credential::new("id", "key"))
            .http_profile(HttpProfile::builder().apigw_endpoint("http://").build())
            .build()
            .expect_err("invalid apigw_endpoint should fail in SdkClient::build");
        assert!(matches!(
            err,
            tencent_cloud_common::SdkError::InvalidEndpoint(_)
        ));
    }
}
