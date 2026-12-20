use bon::bon;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    BaseResponse, ClientProfile, Credential, CredentialHandle, HttpProfile, IntoCredentialHandle,
    Region, SdkClient, SdkRequest, SdkResponse, SdkResult, get_sdk_client_name, reqwest,
};

use crate::domain::get_domain;

/// 边缘安全加速平台 EdgeOne（TEO）API 客户端。
///
/// # Region 说明
///
/// TEO 云 API 公共参数 `Region` **非必填**。本 SDK 默认不注入 Region：
///
/// - [`Client::new`]：就近接入 `teo.tencentcloudapi.com`，请求不带 Region
/// - [`Client::new_with_region`]：锁定地域节点，并在每次请求注入该 Region
/// - [`Client::new_with_endpoint`]：自定义接入域名
/// - [`Client::builder`]：可分别自定义业务 Region 与 endpoint
///
/// # Examples
///
/// ```no_run
/// use tencent_cloud_common::Credential;
/// use tencent_cloud_teo::{Client, DescribeZonesRequest};
///
/// # async fn demo() -> tencent_cloud_common::SdkResult<()> {
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
/// let client = Client::new(credential)?;
/// let resp = client
///     .describe_zones(DescribeZonesRequest::builder().limit(20u64).build())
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
/// use tencent_cloud_common::Credential;
/// use tencent_cloud_teo::Client;
///
/// # fn demo() -> tencent_cloud_common::SdkResult<()> {
/// let client = Client::new(Credential::new("AKIDxxx", "xxx"))?;
/// let handle = client.credential_handle().expect("handle");
/// let shared = Client::builder().credential_handle(handle).build()?;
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
    pub(crate) region: Option<Region>,
}

#[bon]
impl Client {
    /// 使用 Builder 模式构造 TEO 客户端。
    ///
    /// 支持自定义 `endpoint`（如内网域名或测试地址）与注入自定义 [`reqwest::Client`]。
    ///
    /// - `region`：写入每次请求的 `X-TC-Region`（可选）
    /// - `endpoint_region`：仅影响接入域名；为 `None` 时使用就近节点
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
        http_client: Option<reqwest::Client>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        let endpoint_region = endpoint_region.or_else(|| region.clone());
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

    /// 通过 AK/SK 创建客户端，**服务节点使用就近接入**（`teo.tencentcloudapi.com`）。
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
    /// 默认不注入 Region；需要同时锁定地域时请使用 [`Client::builder`]。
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

    /// 执行 TEO 请求并解包业务数据。
    pub(crate) async fn execute<T, R>(&self, mut req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        if req.region.is_none() {
            req.region = self.region.clone();
        }
        let base: BaseResponse<R> = self.inner.execute_raw(req).await?;
        base.into()
    }

    /// 执行无业务返回字段的 TEO 请求。
    ///
    /// 成功时仅保留 `RequestId`，对外返回 [`SdkResponse<()>`]。
    /// （不能直接反序列化为 `()`：响应体仍含 `RequestId` 等字段。）
    pub(crate) async fn execute_no_data<T>(
        &self,
        mut req: SdkRequest<T>,
    ) -> SdkResult<SdkResponse<()>>
    where
        T: Serialize + Send,
    {
        if req.region.is_none() {
            req.region = self.region.clone();
        }
        let base: BaseResponse<EmptyBody> = self.inner.execute_raw(req).await?;
        let resp: SdkResult<SdkResponse<EmptyBody>> = base.into();
        let resp = resp?;
        Ok(SdkResponse::new((), resp.request_id))
    }
}

/// 仅用于吞掉「无业务字段」响应体中的 `RequestId` 等元数据。
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
struct EmptyBody;

/// 将业务 region 写入请求（供单测使用）。
#[cfg(test)]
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
