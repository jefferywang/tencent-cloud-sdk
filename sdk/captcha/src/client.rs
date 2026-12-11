use bon::bon;
use serde::{Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    ClientProfile, Credential, HttpProfile, Region, SdkClient, SdkError, SdkRequest, SdkResponse,
    SdkResult, get_sdk_client_name, reqwest,
};

use crate::{CaptchaResponse, domain::get_domain};

/// 验证码 API 客户端。
///
/// 通过 [`Client::new`] / [`Client::new_with_region`] / [`Client::new_with_params`]
/// 任一构造器创建后，可调用 `crate` 中其它接口方法。
///
/// # Examples
///
/// ```no_run
/// use tencent_cloud_captcha::Client;
/// use tencent_cloud_common::Credential;
///
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
/// let client = Client::new(credential).expect("build client");
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: SdkClient,
}

#[bon]
impl Client {
    /// 使用 Builder 模式构造 Captcha 客户端。
    ///
    /// 支持自定义 `endpoint`（如内网域名或测试地址）与注入自定义 [`reqwest::Client`]。
    #[builder]
    pub fn builder(
        credential: Credential,
        region: Option<Region>,
        #[builder(into)] endpoint: Option<String>,
        http_client: Option<reqwest::Client>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        let endpoint = endpoint.unwrap_or_else(|| get_domain(&region));
        let client = SdkClient::builder()
            .maybe_region(region)
            .credential(credential)
            .maybe_http_client(http_client)
            .client_name(get_sdk_client_name!())
            .endpoint(endpoint)
            .maybe_http_profile(http_profile)
            .maybe_client_profile(client_profile)
            .build()?;

        Ok(Self { inner: client })
    }

    /// 通过 AK/SK 创建客户端。
    ///
    /// 默认使用就近节点（`captcha.tencentcloudapi.com`）。
    /// 如果是金融区域，请使用 [`Client::new_with_region`] 显式指定。
    pub fn new(credential: Credential) -> SdkResult<Self> {
        Self::builder().credential(credential).build()
    }

    /// 通过 AK/SK 和区域创建客户端。
    ///
    /// 指定区域后，将使用对应区域的节点，不会使用就近节点。
    pub fn new_with_region(credential: Credential, region: Region) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .region(region)
            .build()
    }

    /// 创建客户端，可自定义 region / profile。
    ///
    /// - `region` 为 `None`：使用默认就近节点
    /// - `client_profile` 为 `None`：使用默认 [`ClientProfile`]（语言、签名方式等）
    /// - `http_profile` 为 `None`：使用默认 [`HttpProfile`]（请求方法、超时等）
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

    /// 执行**带数据**的 Captcha 请求（如查询类）。
    ///
    /// 响应必须包含业务数据，否则返回 [`SdkError::Unknown`]。
    pub(crate) async fn execute<T, R>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        let base = self.inner.execute_raw::<T, CaptchaResponse<R>>(req).await?;
        let (captcha, request_id) = base.into_inner_with_request_id()?;

        if captcha.captcha_code != 0 && captcha.captcha_code != 1 {
            return Err(SdkError::ApiError {
                code: captcha.captcha_code.to_string(),
                message: captcha.captcha_msg,
                request_id,
            });
        }

        captcha
            .data
            .map(|data| SdkResponse::new(data, request_id.clone()))
            .ok_or_else(|| {
                SdkError::Unknown(format!(
                    "captcha response missing data, request_id={request_id}"
                ))
            })
    }

    /// 执行**不带数据**的 Captcha 请求（如修改/删除类）。
    ///
    /// 成功时只关心 `CaptchaCode`，不解析任何业务字段。
    #[allow(dead_code)]
    pub(crate) async fn execute_no_data<T>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<()>>
    where
        T: Serialize + Send,
    {
        let base = self
            .inner
            .execute_raw::<T, CaptchaResponse<()>>(req)
            .await?;
        let (captcha, request_id) = base.into_inner_with_request_id()?;

        if captcha.captcha_code != 0 && captcha.captcha_code != 1 {
            return Err(SdkError::ApiError {
                code: captcha.captcha_code.to_string(),
                message: captcha.captcha_msg,
                request_id,
            });
        }
        Ok(SdkResponse::new((), request_id))
    }
}
