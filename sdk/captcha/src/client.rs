use bon::bon;
use serde::{Serialize, de::DeserializeOwned};
use tencent_cloud_common::{
    ClientProfile, CloudApiClient, CloudApiConnect, Credential, CredentialHandle, HttpClient,
    HttpProfile, IntoCredentialHandle, Region, RegionBinding, SdkClient, SdkError, SdkRequest,
    SdkResponse, SdkResult, get_sdk_client_name,
};

use crate::{CaptchaResponse, error::captcha_error_code};

/// 验证码 API 客户端。
///
/// 通过 [`crate::CaptchaClient::new`] / [`crate::CaptchaClient::new_with_region`] / [`crate::CaptchaClient::new_with_params`] /
/// [`crate::CaptchaClient::new_with_endpoint`] 任一构造器创建后，可调用 `crate` 中其它接口方法。
///
/// # Examples
///
/// ```no_run
/// use tencent_cloud_captcha::{CaptchaClient, Credential};
///
/// let credential = Credential::builder()
///     .secret_id("AKIDxxx")
///     .secret_key("xxx")
///     .build();
/// let client = CaptchaClient::new(credential).expect("build client");
/// ```
///
/// # 凭证热更新
///
/// [`Clone`] 后的客户端共享同一凭证槽。跨客户端共享时，先取出 handle 再注入：
///
/// ```
/// use tencent_cloud_captcha::{CaptchaClient, Credential};
///
/// # fn demo() -> tencent_cloud_captcha::SdkResult<()> {
/// let client = CaptchaClient::new(Credential::new("AKIDxxx", "xxx"))?;
/// let handle = client.credential_handle().expect("handle");
/// let shared = CaptchaClient::builder().credential_handle(handle).build()?;
/// client.set_credential(Credential::new("AKIDnew", "new"))?;
/// // `shared` 的后续请求也会使用新凭证
/// # let _ = shared;
/// # Ok(())
/// # }
/// ```
///
/// 完整说明见 [`CredentialHandle`](tencent_cloud_common::CredentialHandle)。
/// 推荐使用 [`crate::CaptchaClient`]；`Client` 是同一类型的原名称。
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: CloudApiClient,
}

#[bon]
impl Client {
    /// 使用 Builder 模式构造 Captcha 客户端。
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
        region: Option<Region>,
        #[builder(into)] endpoint: Option<String>,
        http_client: Option<HttpClient>,
        client_profile: Option<ClientProfile>,
        http_profile: Option<HttpProfile>,
    ) -> SdkResult<Self> {
        let endpoint = endpoint.unwrap_or_else(|| crate::domain::get_domain(&region));
        let inner = CloudApiClient::connect(CloudApiConnect {
            service: "captcha",
            client_name: get_sdk_client_name!(),
            credential: Some(credential),
            business_region: region.clone(),
            endpoint_region: region,
            endpoint: Some(endpoint),
            http_client,
            client_profile,
            http_profile,
            region_binding: RegionBinding::SdkClientDefault,
        })?;

        Ok(Self { inner })
    }

    /// 通过 AK/SK 创建客户端。
    ///
    /// 默认使用就近节点（`captcha.tencentcloudapi.com`）。
    /// 如果是金融区域，请使用 [`crate::CaptchaClient::new_with_region`] 显式指定。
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
    /// - `http_profile` 为 `None`：使用默认 [`HttpProfile`]（超时、协议等）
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
    /// 默认不指定 Region；金融区请同时通过 [`crate::CaptchaClient::builder`] 设置 `region`。
    pub fn new_with_endpoint(
        credential: Credential,
        endpoint: impl Into<String>,
    ) -> SdkResult<Self> {
        Self::builder()
            .credential(credential)
            .endpoint(endpoint)
            .build()
    }

    /// 热更新客户端凭证；共享同一 [`CredentialHandle`] 的客户端会同步生效。
    ///
    /// 不需要 `&mut self`。适合刷新 STS 临时密钥。详见 [`crate::CaptchaClient`] 的凭证热更新说明。
    pub fn set_credential(&self, credential: Credential) -> SdkResult<()> {
        self.inner.set_credential(credential)
    }

    /// 获取共享凭证句柄的克隆。
    ///
    /// 把返回值交给另一个客户端的 `credential_handle(...)` 后，两边共用同一凭证槽。
    pub fn credential_handle(&self) -> Option<CredentialHandle> {
        self.inner.credential_handle()
    }

    fn sdk_client(&self) -> &SdkClient {
        self.inner.sdk_client()
    }

    /// 执行**带数据**的 Captcha 请求（如查询类）。
    ///
    /// 响应必须包含业务数据，否则返回 [`SdkError::Unknown`]。
    /// 业务层失败时返回 [`SdkError::ApiError`]，`code` 为 `Captcha.<CaptchaCode>`。
    pub(crate) async fn execute<T, R>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        let base = self
            .sdk_client()
            .execute_raw::<T, CaptchaResponse<R>>(req)
            .await?;
        let (captcha, request_id) = base.into_inner_with_request_id()?;
        reject_captcha_business_error(&captcha, &request_id)?;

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
    /// 业务层失败时返回 [`SdkError::ApiError`]，`code` 为 `Captcha.<CaptchaCode>`。
    pub(crate) async fn execute_no_data<T>(&self, req: SdkRequest<T>) -> SdkResult<SdkResponse<()>>
    where
        T: Serialize + Send,
    {
        let base = self
            .sdk_client()
            .execute_raw::<T, CaptchaResponse<()>>(req)
            .await?;
        let (captcha, request_id) = base.into_inner_with_request_id()?;
        reject_captcha_business_error(&captcha, &request_id)?;
        Ok(SdkResponse::new((), request_id))
    }
}

impl<S: client_builder::State> ClientBuilder<S> {
    /// 注入已有 [`CredentialHandle`]，便于多个客户端共享热更新。
    ///
    /// 与 [`credential`](Self::credential) 写入同一个槽。传入 handle 后，
    /// 对该客户端或其他共享方调用 [`crate::CaptchaClient::set_credential`]，所有共享方都会看到新凭证。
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

fn reject_captcha_business_error<T>(
    captcha: &CaptchaResponse<T>,
    request_id: &str,
) -> SdkResult<()> {
    if captcha.captcha_code != 0 && captcha.captcha_code != 1 {
        return Err(SdkError::ApiError {
            code: captcha_error_code(captcha.captcha_code),
            message: captcha.captcha_msg.clone(),
            request_id: request_id.to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(code: i64, msg: &str) -> CaptchaResponse<()> {
        CaptchaResponse {
            captcha_code: code,
            captcha_msg: msg.into(),
            data: None,
        }
    }

    #[test]
    fn success_codes_are_accepted() {
        reject_captcha_business_error(&response(0, "OK"), "rid-0").unwrap();
        reject_captcha_business_error(&response(1, "OK"), "rid-1").unwrap();
    }

    #[test]
    fn business_error_uses_namespaced_code() {
        let err = reject_captcha_business_error(&response(7, "captcha no match"), "rid-7")
            .expect_err("CaptchaCode 7 should fail");
        match err {
            SdkError::ApiError {
                code,
                message,
                request_id,
            } => {
                assert_eq!(code, "Captcha.7");
                assert_eq!(message, "captcha no match");
                assert_eq!(request_id, "rid-7");
            }
            other => panic!("expected ApiError, got {other:?}"),
        }
    }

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
                    .apigw_endpoint("captcha.apigateway.example.com")
                    .build(),
            )
            .build()
            .expect("valid backup / apigw endpoints should build");

        let err = Client::builder()
            .credential(Credential::new("id", "key"))
            .http_profile(HttpProfile::builder().apigw_endpoint("http://").build())
            .build()
            .expect_err("invalid apigw_endpoint should fail in SdkClient::build");
        assert!(matches!(err, SdkError::InvalidEndpoint(_)));
    }
}
