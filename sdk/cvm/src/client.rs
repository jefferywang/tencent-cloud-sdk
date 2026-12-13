use bon::bon;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    BaseResponse, ClientProfile, Credential, HttpProfile, Region, SdkClient, SdkRequest,
    SdkResponse, SdkResult, get_sdk_client_name, reqwest,
};

use crate::domain::get_domain;

/// 云服务器（CVM）API 客户端。
///
/// # Region 是必填项
///
/// CVM 资源按地域隔离，云 API 公共参数 `Region` 为必填。
/// 创建客户端时传入的业务 [`Region`] 会自动写入每次请求的 `X-TC-Region`。
///
/// # 服务节点选项
///
/// 业务 region 与接入域名可解耦。默认使用就近接入
/// `cvm.tencentcloudapi.com`（仅非金融区，见
/// [请求结构](https://cloud.tencent.com/document/product/213/15691)）。
///
/// | 构造器 | 业务 Region | 服务节点 endpoint |
/// |---|---|---|
/// | [`Client::new`] | 必填 | 就近节点（默认） |
/// | [`Client::new_with_region`] | 必填 | 跟随业务 region |
/// | [`Client::new_with_params`] | 必填 | 由参数显式控制 |
/// | [`Client::new_with_endpoint`] | 必填 | 自定义域名（如内网） |
///
/// 金融区（上海金融 / 深圳金融）与非金融区隔离，须使用
/// [`Client::new_with_region`] 或 [`Client::new_with_params`] 指定金融区域名，
/// 且与业务 `Region` 保持一致。
///
/// # Examples
///
/// ```no_run
/// use tencent_cloud_common::{Credential, Region};
/// use tencent_cloud_cvm::{Client, DescribeInstancesRequest};
///
/// # async fn demo() -> tencent_cloud_common::SdkResult<()> {
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
/// let client = Client::new(credential, Region::Guangzhou)?;
/// let resp = client
///     .describe_instances(DescribeInstancesRequest::builder().limit(20).build())
///     .await?;
/// println!("total={:?}", resp.total_count);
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
    /// 使用 Builder 模式构造 CVM 客户端。
    ///
    /// 支持自定义 `endpoint`（如内网域名或测试地址）与注入自定义 [`reqwest::Client`]。
    #[builder]
    pub fn builder(
        credential: Credential,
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

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点使用就近接入**
    /// （`cvm.tencentcloudapi.com`）。
    ///
    /// 金融区请使用 [`Client::new_with_region`]。
    pub fn new(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .build()
    }

    /// 通过 AK/SK 和业务 `region` 创建客户端，**服务节点跟随业务 region**。
    ///
    /// 例如 `region = Region::Guangzhou` 时连接 `cvm.ap-guangzhou.tencentcloudapi.com`。
    /// 金融区必须使用本方法（或 [`Client::builder`]）指定对应域名。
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
    /// - `None`：就近接入 `cvm.tencentcloudapi.com`（与 [`Client::new`] 一致）
    /// - `Some(r)`：`cvm.{r}.tencentcloudapi.com`，可与业务 `region` 不同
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

    /// 执行 CVM 请求并解包业务数据。
    pub(crate) async fn execute<T, R>(&self, mut req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        bind_request_region(&mut req, &self.region);
        let base: BaseResponse<R> = self.inner.execute_raw(req).await?;
        base.into()
    }

    /// 执行无业务返回字段的 CVM 请求。
    ///
    /// 成功时仅保留 `RequestId`，对外返回 [`SdkResponse<()>`]。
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

/// 仅用于吞掉「无业务字段」响应体中的 `RequestId` 等元数据。
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
struct EmptyBody;

/// 将客户端绑定的业务 [`Region`] 写入请求（对应公共参数 / `X-TC-Region`）。
pub(crate) fn bind_request_region<T: Serialize>(req: &mut SdkRequest<T>, region: &Region) {
    req.region = Some(region.clone());
}
