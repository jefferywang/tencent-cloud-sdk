use bon::bon;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    BaseResponse, ClientProfile, Credential, CredentialHandle, HttpProfile, IntoCredentialHandle,
    Region, SdkClient, SdkRequest, SdkResponse, SdkResult, get_sdk_client_name, reqwest,
};

use crate::domain::get_domain;

/// 轻量应用服务器（Lighthouse）API 客户端。
///
/// # Region 是必填项
///
/// Lighthouse 资源按地域隔离，云 API 公共参数 `Region` 为必填。
/// 创建客户端时传入的业务 [`Region`] 会自动写入每次请求的 `X-TC-Region`。
///
/// # 服务节点选项
///
/// 默认使用就近接入 `lighthouse.tencentcloudapi.com`。
///
/// | 构造器 | 业务 Region | 服务节点 endpoint |
/// |---|---|---|
/// | [`Client::new`] | 必填 | 就近节点（默认） |
/// | [`Client::new_with_region`] | 必填 | 跟随业务 region |
/// | [`Client::new_with_params`] | 必填 | 由参数显式控制 |
/// | [`Client::new_with_endpoint`] | 必填 | 自定义域名 |
///
/// # Examples
///
/// ```no_run
/// use tencent_cloud_common::{Credential, Region};
/// use tencent_cloud_lighthouse::{Client, DescribeInstancesRequest};
///
/// # async fn demo() -> tencent_cloud_common::SdkResult<()> {
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
/// let client = Client::new(credential, Region::Guangzhou)?;
/// let resp = client
///     .describe_instances(DescribeInstancesRequest::builder().limit(20u64).build())
///     .await?;
/// println!("total={}", resp.total_count);
/// # Ok(())
/// # }
/// ```
///
/// # 凭证热更新
///
/// [`Clone`] 后的客户端共享同一凭证槽。跨客户端共享时，先取出 handle 再注入：
///
/// ```
/// use tencent_cloud_common::{Credential, Region};
/// use tencent_cloud_lighthouse::Client;
///
/// # fn demo() -> tencent_cloud_common::SdkResult<()> {
/// let client = Client::new(Credential::new("AKIDxxx", "xxx"), Region::Guangzhou)?;
/// let handle = client.credential_handle().expect("handle");
/// let shared = Client::builder()
///     .credential_handle(handle)
///     .region(Region::Shanghai)
///     .build()?;
/// client.set_credential(Credential::new("AKIDnew", "new"))?;
/// // `shared` 的后续请求也会使用新凭证
/// # let _ = shared;
/// # Ok(())
/// # }
/// ```
///
/// 完整说明见 [`CredentialHandle`](tencent_cloud_common::CredentialHandle)。
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: SdkClient,
    pub(crate) region: Region,
}

#[bon]
impl Client {
    /// 使用 Builder 模式构造 Lighthouse 客户端。
    ///
    /// `credential` 接受 [`Credential`]（创建独立句柄）或已有 [`CredentialHandle`]（共享热更新）。
    /// 共享场景也可调用 [`ClientBuilder::credential_handle`]。
    #[builder]
    pub fn builder(
        #[builder(with = |credential: impl IntoCredentialHandle| credential.into_credential_handle())]
        credential: CredentialHandle,
        region: Region,
        endpoint_region: Option<Region>,
        #[builder(into)] endpoint: Option<String>,
        http_client: Option<reqwest::Client>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        let endpoint = endpoint.unwrap_or_else(|| get_domain(&endpoint_region));
        let client = SdkClient::builder()
            .maybe_region(endpoint_region)
            .credential(credential)
            .maybe_http_client(http_client)
            .client_name(get_sdk_client_name!())
            .endpoint(endpoint)
            .maybe_http_profile(http_profile)
            .maybe_client_profile(client_profile)
            .build()?;

        Ok(Self {
            inner: client,
            region,
        })
    }

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点使用就近接入**。
    pub fn new(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .build()
    }

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点跟随业务 region**。
    pub fn new_with_region(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region.clone())
            .endpoint_region(region)
            .build()
    }

    /// 创建客户端，可自定义服务节点和 profile。
    pub fn new_with_params(
        credential: Credential,
        region: Region,
        endpoint_region: Option<Region>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .maybe_endpoint_region(endpoint_region)
            .maybe_client_profile(client_profile)
            .maybe_http_profile(http_profile)
            .build()
    }

    /// 使用自定义接入域名创建客户端。
    pub fn new_with_endpoint(
        credential: Credential,
        region: Region,
        endpoint: impl Into<String>,
    ) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .endpoint(endpoint)
            .build()
    }

    /// 返回客户端绑定的业务 [`Region`]。
    pub fn region(&self) -> &Region {
        &self.region
    }

    /// 热更新客户端凭证；共享同一 [`CredentialHandle`] 的客户端会同步生效。
    ///
    /// 不需要 `&mut self`。适合刷新 STS 临时密钥。详见 [`Client`] 的凭证热更新说明。
    pub fn set_credential(&self, credential: Credential) -> SdkResult<()> {
        self.inner.set_credential(credential)
    }

    /// 获取共享凭证句柄的克隆。
    ///
    /// 把返回值交给另一个客户端的 `credential_handle(...)` 后，两边共用同一凭证槽。
    pub fn credential_handle(&self) -> Option<CredentialHandle> {
        self.inner.credential_handle()
    }

    pub(crate) async fn execute<T, R>(&self, mut req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        bind_request_region(&mut req, &self.region);
        let base: BaseResponse<R> = self.inner.execute_raw(req).await?;
        base.into()
    }

    pub(crate) async fn execute_no_data<T>(
        &self,
        mut req: SdkRequest<T>,
    ) -> SdkResult<SdkResponse<()>>
    where
        T: Serialize + Send,
    {
        bind_request_region(&mut req, &self.region);
        let base: BaseResponse<EmptyBody> = self.inner.execute_raw(req).await?;
        let resp: SdkResult<SdkResponse<EmptyBody>> = base.into();
        let resp = resp?;
        Ok(SdkResponse::new((), resp.request_id))
    }
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
struct EmptyBody;

pub(crate) fn bind_request_region<T: Serialize>(req: &mut SdkRequest<T>, region: &Region) {
    req.region = Some(region.clone());
}

impl<S: client_builder::State> ClientBuilder<S> {
    /// 注入已有 [`CredentialHandle`]，便于多个客户端共享热更新。
    ///
    /// 与 [`credential`](Self::credential) 写入同一个槽。传入 handle 后，
    /// 对该客户端或其他共享方调用 [`Client::set_credential`]，所有共享方都会看到新凭证。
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
