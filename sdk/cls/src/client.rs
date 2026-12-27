use bon::bon;
use serde::{Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    ClientProfile, CloudApiClient, CloudApiConnect, Credential, CredentialHandle, EventStream,
    HttpClient, HttpProfile, IntoCredentialHandle, Region, RegionBinding, SdkRequest, SdkResponse,
    SdkResult, get_sdk_client_name, normalize_endpoint,
};

/// 日志服务（CLS）API 客户端。
///
/// # Region 是必填项
///
/// CLS 资源按地域隔离，全部接口的公共参数 `Region` 均为必填。
/// 创建客户端时传入的业务 [`Region`] 会自动写入每次请求的 `X-TC-Region`。
///
/// # 服务节点选项
///
/// 业务 region 与接入域名可解耦。默认使用就近接入
/// `cls.tencentcloudapi.com`（仅非金融区，见
/// [请求结构](https://cloud.tencent.com/document/product/614/56473)）。
///
/// | 构造器 | 业务 Region | 服务节点 endpoint |
/// |---|---|---|
/// | [`crate::ClsClient::new`] | 必填 | 就近节点（默认） |
/// | [`crate::ClsClient::new_with_region`] | 必填 | 跟随业务 region |
/// | [`crate::ClsClient::new_with_params`] | 必填 | 由参数显式控制 |
/// | [`crate::ClsClient::new_with_endpoint`] | 必填 | 自定义域名（如内网） |
///
/// 金融区（上海金融 / 深圳金融）与非金融区隔离，须使用
/// [`crate::ClsClient::new_with_region`] 或 [`crate::ClsClient::new_with_params`] 指定金融区域名，
/// 且与业务 `Region` 保持一致。
///
/// AI 接口（`ChatCompletions`）使用独立域名，不受上表影响。默认为公网域名
/// [`crate::AI_ENDPOINT`]，内网环境请通过 [`crate::ClsClient::builder`] 设置 `ai_endpoint`：
///
/// ```
/// use tencent_cloud_cls::{AI_INTERNAL_ENDPOINT, ClsClient, Credential, Region};
///
/// # fn demo() -> tencent_cloud_cls::SdkResult<()> {
/// let client = ClsClient::builder()
///     .credential(Credential::new("AKIDxxx", "xxx"))
///     .region(Region::Guangzhou)
///     .endpoint("cls.internal.tencentcloudapi.com")
///     .ai_endpoint(AI_INTERNAL_ENDPOINT)
///     .build()?;
/// # let _ = client;
/// # Ok(())
/// # }
/// ```
///
/// # Examples
///
/// ```no_run
/// use tencent_cloud_cls::{ClsClient, Credential, DescribeTopicsRequest, Region};
///
/// # async fn demo() -> tencent_cloud_cls::SdkResult<()> {
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
/// let client = ClsClient::new(credential, Region::Guangzhou)?;
/// let resp = client
///     .describe_topics(DescribeTopicsRequest::builder().limit(20u64).build())
///     .await?;
/// println!("total={:?}", resp.total_count);
/// # Ok(())
/// # }
/// ```
///
/// # 凭证热更新
///
/// [`Clone`] 后的客户端共享同一凭证槽。跨客户端共享时，先取出 handle 再注入：
///
/// ```
/// use tencent_cloud_cls::{ClsClient, Credential, Region};
///
/// # fn demo() -> tencent_cloud_cls::SdkResult<()> {
/// let client = ClsClient::new(Credential::new("AKIDxxx", "xxx"), Region::Guangzhou)?;
/// let handle = client.credential_handle().expect("handle");
/// let shared = ClsClient::builder()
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
/// 完整说明见 [`CredentialHandle`]。
/// 推荐使用 [`crate::ClsClient`]；`Client` 是同一类型的原名称。
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: CloudApiClient,
    pub(crate) region: Region,
    pub(crate) ai_endpoint: String,
}

#[bon]
impl Client {
    /// 使用 Builder 模式构造 CLS 客户端。
    ///
    /// 支持自定义 `endpoint`（如内网域名或测试地址）与注入自定义 [`HttpClient`]。
    /// 未注入时复用进程内共享 HTTP 客户端。注入自定义客户端时不要再设置 [`HttpProfile::proxy`]，代理应配在该客户端上。
    ///
    /// `ai_endpoint` 只影响 AI 接口，默认 [`crate::AI_ENDPOINT`]；`endpoint` 不影响 AI 接口。
    ///
    /// 地域熔断备用地址通过 [`ClientProfile::backup_endpoint`] 配置；
    /// API 网关地址通过 [`HttpProfile::apigw_endpoint`] 配置。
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
        #[builder(into)] ai_endpoint: Option<String>,
        http_client: Option<HttpClient>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        let endpoint = endpoint.unwrap_or_else(|| crate::domain::get_domain(&endpoint_region));
        let ai_endpoint =
            normalize_endpoint(ai_endpoint.as_deref().unwrap_or(crate::domain::AI_ENDPOINT))?;
        let inner = CloudApiClient::connect(CloudApiConnect {
            service: crate::SERVICE_NAME,
            client_name: get_sdk_client_name!(),
            credential: Some(credential),
            business_region: Some(region.clone()),
            endpoint_region,
            endpoint: Some(endpoint),
            http_client,
            client_profile,
            http_profile,
            region_binding: RegionBinding::Overwrite,
        })?;

        Ok(Self {
            inner,
            region,
            ai_endpoint,
        })
    }

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点使用就近接入**
    /// （`cls.tencentcloudapi.com`）。
    ///
    /// 金融区请使用 [`crate::ClsClient::new_with_region`]。
    pub fn new(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .build()
    }

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点跟随业务 region**。
    ///
    /// 例如 `region = Region::Guangzhou` 时连接 `cls.ap-guangzhou.tencentcloudapi.com`。
    /// 金融区必须使用本方法（或 [`crate::ClsClient::builder`]）指定对应域名。
    pub fn new_with_region(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region.clone())
            .endpoint_region(region)
            .build()
    }

    /// 创建客户端，可自定义服务节点和 [`ClientProfile`] / [`HttpProfile`]。
    ///
    /// `endpoint_region` 控制接入域名：
    /// - `None`：就近接入 `cls.tencentcloudapi.com`（与 [`crate::ClsClient::new`] 一致）
    /// - `Some(r)`：`cls.{r}.tencentcloudapi.com`，可与业务 `region` 不同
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

    /// 使用自定义接入域名创建客户端（如内网域名）。
    ///
    /// 业务 [`Region`] 仍会写入每次请求的 `X-TC-Region`。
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

    /// 返回客户端绑定的业务 [`Region`]（写入 `X-TC-Region`）。
    pub fn region(&self) -> &Region {
        &self.region
    }

    /// 热更新客户端凭证；共享同一 [`CredentialHandle`] 的客户端会同步生效。
    ///
    /// 不需要 `&mut self`。适合刷新 STS 临时密钥。详见 [`crate::ClsClient`] 的凭证热更新说明。
    pub fn set_credential(&self, credential: Credential) -> SdkResult<()> {
        self.inner.set_credential(credential)
    }

    /// 获取共享凭证句柄的克隆。
    ///
    /// 把返回值交给另一个客户端的 `credential_handle(...)` 后，两边共用同一凭证槽。
    pub fn credential_handle(&self) -> Option<CredentialHandle> {
        self.inner.credential_handle()
    }

    /// 执行 CLS 请求并解包业务数据。
    pub(crate) async fn execute<T, R>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        self.inner.execute(req).await
    }

    /// 执行流式 CLS 请求。
    pub(crate) async fn execute_stream<T, R>(&self, req: SdkRequest<T>) -> SdkResult<EventStream<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned,
    {
        self.inner.execute_stream(req).await
    }

    /// 执行无业务返回字段的 CLS 请求。
    ///
    /// 成功时仅保留 `RequestId`，对外返回 [`SdkResponse<()>`]。
    pub(crate) async fn execute_no_data<T>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<()>>
    where
        T: Serialize + Send,
    {
        self.inner.execute_no_data(req).await
    }
}

impl<S: client_builder::State> ClientBuilder<S> {
    /// 注入已有 [`CredentialHandle`]，便于多个客户端共享热更新。
    ///
    /// 与 [`credential`](Self::credential) 写入同一个槽。传入 handle 后，
    /// 对该客户端或其他共享方调用 [`crate::ClsClient::set_credential`]，所有共享方都会看到新凭证。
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
    fn client_forwards_credential_hot_reload() {
        let client = Client::new(Credential::new("id-1", "key-1"), Region::Guangzhou).unwrap();
        let handle = client.credential_handle().expect("handle");
        client
            .set_credential(Credential::new("id-2", "key-2"))
            .unwrap();
        assert_eq!(handle.snapshot().secret_id(), "id-2");
        assert_eq!(client.region(), &Region::Guangzhou);
    }

    #[test]
    fn builder_accepts_shared_credential_handle() {
        let handle = Credential::new("id-1", "key-1").into_handle();
        let a = Client::builder()
            .credential_handle(handle.clone())
            .region(Region::Guangzhou)
            .build()
            .unwrap();
        let b = Client::builder()
            .credential_handle(handle)
            .region(Region::Shanghai)
            .build()
            .unwrap();
        a.set_credential(Credential::new("id-2", "key-2")).unwrap();
        assert_eq!(
            b.credential_handle().unwrap().snapshot().secret_id(),
            "id-2"
        );
    }
}
