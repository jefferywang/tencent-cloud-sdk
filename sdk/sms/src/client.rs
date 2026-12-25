use bon::bon;
use serde::{Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    ClientProfile, CloudApiClient, CloudApiConnect, Credential, CredentialHandle, HttpClient,
    HttpProfile, IntoCredentialHandle, Region, RegionBinding, SdkRequest, SdkResponse, SdkResult,
    get_sdk_client_name,
};

/// 腾讯云短信 API 客户端。
///
/// # Region 是必填项
///
/// 腾讯云 SMS 所有接口都要求公共参数 `Region`，实现上写入 `X-TC-Region` 请求头，但**短信资源本身不区分地域**。
/// 因此本 SDK 在创建客户端时强制传入一个 `Region` 作为**业务 region**：
/// 该 region 会写入每次请求的 `X-TC-Region`，调用方法时**无需再传**。
///
/// # 服务节点选项
///
/// 业务 region 与服务节点 endpoint **完全解耦**。本 SDK 默认走**就近节点**
/// （`sms.tencentcloudapi.com`，由腾讯云 DNS 智能解析到延迟最低的集群），
/// 也允许显式指定某个地域节点：
///
/// | 构造器 | 业务 Region | 服务节点 endpoint |
/// |---|---|---|
/// | [`crate::SmsClient::new`] | 必填 | 就近节点（默认） |
/// | [`crate::SmsClient::new_with_region`] | 必填 | 跟随业务 region |
/// | [`crate::SmsClient::new_with_params`] | 必填 | 由参数显式控制 |
/// | [`crate::SmsClient::new_with_endpoint`] | 必填 | 自定义域名 |
///
/// 大多数场景下推荐直接使用 [`crate::SmsClient::new`]：延迟更低、且不会被某个节点故障影响。
/// 只有当你需要把流量锁定到具体地域（例如金融区合规、网络专线、灰度等），
/// 才使用 [`crate::SmsClient::new_with_region`] 或 [`crate::SmsClient::new_with_params`]。
///
/// # Examples
///
/// ```no_run
/// # use tencent_cloud_sms::{SmsClient, Credential, Region, SendSmsRequest};
/// # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
///
/// // 业务 region = 广州，服务节点 = 就近节点（推荐）
/// let client = SmsClient::new(credential, Region::Guangzhou)?;
///
/// let req = SendSmsRequest::builder()
///     .phone_number_set(vec!["+8618501234444".into()])
///     .sms_sdk_app_id("1400006666")
///     .template_id("1110")
///     .sign_name("腾讯云")
///     .build();
/// client.send_sms(req).await?;
/// # Ok(())
/// # }
/// ```
///
/// # 凭证热更新
///
/// [`Clone`] 后的客户端共享同一凭证槽。跨客户端共享时，先取出 handle 再注入：
///
/// ```
/// use tencent_cloud_sms::{SmsClient, Credential, Region};
///
/// # fn demo() -> tencent_cloud_sms::SdkResult<()> {
/// let client = SmsClient::new(Credential::new("AKIDxxx", "xxx"), Region::Guangzhou)?;
/// let handle = client.credential_handle().expect("handle");
/// let shared = SmsClient::builder()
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
/// 推荐使用 [`crate::SmsClient`]；`Client` 是同一类型的原名称。
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: CloudApiClient,
    pub(crate) region: Region,
}

#[bon]
impl Client {
    /// 使用 Builder 模式构造 SMS 客户端。
    ///
    /// 支持自定义 `endpoint`（如内网域名或测试地址）与注入自定义 [`HttpClient`]。
    /// 未注入时复用进程内共享 HTTP 客户端。注入自定义客户端时不要再设置 [`HttpProfile::proxy`]，代理应配在该客户端上。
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
        http_client: Option<HttpClient>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        let endpoint = endpoint.unwrap_or_else(|| crate::domain::get_domain(&endpoint_region));
        let inner = CloudApiClient::connect(CloudApiConnect {
            service: "sms",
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

        Ok(Self { inner, region })
    }

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点使用就近节点**
    /// （`sms.tencentcloudapi.com`，由腾讯云 DNS 智能解析到延迟最低的集群）。
    ///
    /// 这是大多数场景的推荐选择。如需锁定具体地域节点，请使用
    /// [`crate::SmsClient::new_with_region`] 或 [`crate::SmsClient::builder`]。
    pub fn new(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .build()
    }

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点跟随业务 region**。
    ///
    /// 例如 `region = Region::Guangzhou` 时连接 `sms.ap-guangzhou.tencentcloudapi.com`。
    /// 适用于需要把流量锁定到具体地域的场景（金融区合规、网络专线、灰度等）。
    pub fn new_with_region(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region.clone())
            .endpoint_region(region)
            .build()
    }

    /// 旧名称，等价于 [`crate::SmsClient::new_with_region`]。
    #[deprecated(note = "use Client::new_with_region")]
    pub fn new_with_local_endpoint(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::new_with_region(credential, region)
    }

    /// 创建客户端，可自定义服务节点和 [`ClientProfile`] / [`HttpProfile`]。
    ///
    /// 参数 `endpoint_region` 控制服务节点 endpoint：
    /// - `None`：就近节点 `sms.tencentcloudapi.com`（默认，与 [`crate::SmsClient::new`] 一致）
    /// - `Some(r)`：使用 `r` 对应的节点（如 `sms.ap-guangzhou.tencentcloudapi.com`），
    ///   `r` 可以与业务 `region` **不同**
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
    /// 业务 [`Region`] 仍会写入每次请求。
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

    /// 返回客户端绑定的业务 [`Region`]（写入每次请求的 `X-TC-Region`）。
    pub fn region(&self) -> &Region {
        &self.region
    }

    /// 热更新客户端凭证；共享同一 [`CredentialHandle`] 的客户端会同步生效。
    ///
    /// 不需要 `&mut self`。适合刷新 STS 临时密钥。详见 [`crate::SmsClient`] 的凭证热更新说明。
    pub fn set_credential(&self, credential: Credential) -> SdkResult<()> {
        self.inner.set_credential(credential)
    }

    /// 获取共享凭证句柄的克隆。
    ///
    /// 把返回值交给另一个客户端的 `credential_handle(...)` 后，两边共用同一凭证槽。
    pub fn credential_handle(&self) -> Option<CredentialHandle> {
        self.inner.credential_handle()
    }

    /// 执行短信请求并解包业务数据。
    ///
    /// 短信接口的 Response 直接包含业务字段（如 `AddTemplateStatus`），
    /// 不像 captcha 有外层的 `CaptchaCode` 包装。
    pub(crate) async fn execute<T, R>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        self.inner.execute(req).await
    }
}

impl<S: client_builder::State> ClientBuilder<S> {
    /// 注入已有 [`CredentialHandle`]，便于多个客户端共享热更新。
    ///
    /// 与 [`credential`](Self::credential) 写入同一个槽。传入 handle 后，
    /// 对该客户端或其他共享方调用 [`crate::SmsClient::set_credential`]，所有共享方都会看到新凭证。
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
    fn client_binds_business_region() {
        let client = Client::new(Credential::new("id", "key"), Region::Guangzhou).unwrap();
        assert_eq!(client.region().as_str(), "ap-guangzhou");
    }

    #[test]
    fn client_forwards_credential_hot_reload() {
        let client = Client::new(Credential::new("id-1", "key-1"), Region::Guangzhou).unwrap();
        let handle = client.credential_handle().expect("handle");
        client
            .set_credential(Credential::new("id-2", "key-2"))
            .unwrap();
        let snapshot = handle.snapshot();
        assert_eq!(snapshot.secret_id(), "id-2");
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
        let snapshot = b.credential_handle().unwrap();
        assert_eq!(snapshot.snapshot().secret_id(), "id-2");
    }

    #[test]
    fn builder_accepts_profile_backup_and_apigw_endpoint() {
        Client::builder()
            .credential(Credential::new("id", "key"))
            .region(Region::Guangzhou)
            .client_profile(
                ClientProfile::builder()
                    .backup_endpoint("ap-beijing.tencentcloudapi.com")
                    .build(),
            )
            .http_profile(
                HttpProfile::builder()
                    .apigw_endpoint("sms.apigateway.example.com")
                    .build(),
            )
            .build()
            .expect("valid backup / apigw endpoints should build");

        let err = Client::builder()
            .credential(Credential::new("id", "key"))
            .region(Region::Guangzhou)
            .http_profile(HttpProfile::builder().apigw_endpoint("http://").build())
            .build()
            .expect_err("invalid apigw_endpoint should fail in SdkClient::build");
        assert!(matches!(
            err,
            tencent_cloud_common::SdkError::InvalidEndpoint(_)
        ));
    }
}
