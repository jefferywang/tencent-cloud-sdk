use bon::bon;
use serde::{Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    BaseResponse, ClientProfile, Credential, HttpProfile, Region, SdkClient, SdkRequest,
    SdkResponse, SdkResult, get_sdk_client_name, reqwest,
};

use crate::domain::get_domain;

/// 腾讯云安全凭证服务 API 客户端。
///
/// # Region 是必填项
///
/// 腾讯云 STS 所有接口都要求请求体携带 `Region` 字段，但**凭证服务资源本身不区分地域**。
/// 因此本 SDK 在创建客户端时强制传入一个 `Region` 作为**业务 region**：
/// 该 region 会作为每次 API 请求的 `Region` 参数自动注入，调用方法时**无需再传**。
///
/// # 服务节点选项
///
/// 业务 region 与服务节点 endpoint **完全解耦**。本 SDK 默认走**就近节点**
/// （`sts.tencentcloudapi.com`，由腾讯云 DNS 智能解析到延迟最低的集群），
/// 也允许显式指定某个地域节点：
///
/// | 构造器 | 业务 Region | 服务节点 endpoint |
/// |---|---|---|
/// | [`Client::new`] | 必填 | 就近节点（默认） |
/// | [`Client::new_with_local_endpoint`] | 必填 | 跟随业务 region |
/// | [`Client::new_with_params`] | 必填 | 由参数显式控制 |
///
/// 大多数场景下推荐直接使用 [`Client::new`]：延迟更低、且不会被某个节点故障影响。
/// 只有当你需要把流量锁定到具体地域（例如金融区合规、网络专线、灰度等），
/// 才使用 [`Client::new_with_local_endpoint`] 或 [`Client::new_with_params`]。
///
/// # Examples
///
/// ```no_run
/// # use tencent_cloud_sts::{Client, AssumeRoleRequest};
/// # use tencent_cloud_common::{Credential, Region};
/// # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
///
/// // 业务 region = 广州，服务节点 = 就近节点（推荐）
/// let client = Client::new(credential, Region::Guangzhou)?;
///
/// let req = AssumeRoleRequest::builder()
///     .role_arn("qcs::cam::uin/12345678:roleName/testRoleName")
///     .role_session_name("cts")
///     .build();
/// let resp = client.assume_role(req).await?;
/// # let _ = resp;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: SdkClient,
    pub(crate) region: Region,
}

#[bon]
impl Client {
    /// 使用 Builder 模式构造 STS 客户端。
    ///
    /// 支持自定义 `endpoint`（如内网域名或测试地址）、注入自定义 [`reqwest::Client`]，
    /// 以及省略 `credential` 构建匿名客户端（用于 `AssumeRoleWithSAML` / `AssumeRoleWithWebIdentity`）。
    #[builder]
    pub fn builder(
        credential: Option<Credential>,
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
            .maybe_credential(credential)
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

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点使用就近节点**
    /// （`sts.tencentcloudapi.com`，由腾讯云 DNS 智能解析到延迟最低的集群）。
    ///
    /// 这是大多数场景的推荐选择。如需锁定具体地域节点，请使用
    /// [`Client::new_with_local_endpoint`] 或 [`Client::builder`]。
    pub fn new(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .build()
    }

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点跟随业务 region**。
    ///
    /// 例如 `region = Region::Guangzhou` 时连接 `sts.ap-guangzhou.tencentcloudapi.com`。
    /// 适用于需要把流量锁定到具体地域的场景（金融区合规、网络专线、灰度等）。
    pub fn new_with_local_endpoint(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region.clone())
            .endpoint_region(region)
            .build()
    }

    /// 创建客户端，可自定义服务节点和 [`ClientProfile`] / [`HttpProfile`]。
    ///
    /// 参数 `endpoint_region` 控制服务节点 endpoint：
    /// - `None`：就近节点 `sts.tencentcloudapi.com`（默认，与 [`Client::new`] 一致）
    /// - `Some(r)`：使用 `r` 对应的节点（如 `sts.ap-guangzhou.tencentcloudapi.com`），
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

    /// 创建匿名（无凭证）客户端，仅用于调用免签名接口：
    /// [`Client::assume_role_with_saml`] 与 [`Client::assume_role_with_web_identity`]。
    ///
    /// 若使用匿名客户端调用需要签名的接口，将返回 [`SdkError::MissingCredential`](tencent_cloud_common::SdkError::MissingCredential)。
    pub fn new_anonymous(region: Region) -> SdkResult<Self> {
        Self::builder().region(region).build()
    }

    /// 创建匿名（无凭证）客户端，可自定义服务节点和 [`ClientProfile`] / [`HttpProfile`]。
    pub fn new_anonymous_with_params(
        region: Region,
        endpoint_region: Option<Region>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        Self::builder()
            .region(region)
            .maybe_endpoint_region(endpoint_region)
            .maybe_client_profile(client_profile)
            .maybe_http_profile(http_profile)
            .build()
    }

    /// 返回客户端绑定的业务 [`Region`]（即每次 API 请求注入的 `Region` 参数）。
    pub fn region(&self) -> &Region {
        &self.region
    }

    /// 执行 STS 请求并解包业务数据。
    ///
    /// 在发送前把客户端绑定的业务 `region` 注入请求，再调用底层
    /// [`SdkClient`] 完成签名、发送与 `Response` 解包。
    pub(crate) async fn execute<T, R>(&self, mut req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        req.region = Some(self.region.clone());
        let base: BaseResponse<R> = self.inner.execute_raw(req).await?;
        base.into()
    }
}
