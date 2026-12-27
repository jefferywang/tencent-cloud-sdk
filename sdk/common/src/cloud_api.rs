use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{
    BaseResponse, ClientProfile, CredentialHandle, EventStream, HttpProfile, Region, SdkClient,
    SdkRequest, SdkResponse, SdkResult,
};

/// 云 API 产品客户端如何把业务 Region 写入请求。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionBinding {
    /// 每次请求都覆盖为客户端绑定的业务 Region。
    Overwrite,
    /// 仅在请求尚未指定 Region 时写入客户端绑定值。
    FillIfMissing,
    /// 不改请求 Region，交给 [`SdkClient`] 的默认 Region。
    SdkClientDefault,
}

/// 构造 [`CloudApiClient`] 所需的公共参数。
#[derive(Debug, Clone)]
pub struct CloudApiConnect {
    /// 产品服务名，用于拼接默认接入域名，例如 `cvm`。
    pub service: &'static str,
    /// SDK 客户端名称，写入请求标识。
    pub client_name: String,
    /// 凭证句柄。匿名客户端可省略。
    pub credential: Option<CredentialHandle>,
    /// 写入请求的业务 Region。
    pub business_region: Option<Region>,
    /// 决定默认接入域名和 [`SdkClient`] 默认 Region。
    pub endpoint_region: Option<Region>,
    /// 自定义接入域名。未设置时按 `endpoint_region` 拼接。
    pub endpoint: Option<String>,
    /// 自定义 HTTP 客户端。
    pub http_client: Option<crate::HttpClient>,
    /// 客户端配置。
    pub client_profile: Option<ClientProfile>,
    /// HTTP 配置。
    pub http_profile: Option<HttpProfile>,
    /// 业务 Region 写入策略。
    pub region_binding: RegionBinding,
}

/// 云 API 产品客户端的公共包装。
///
/// 产品 crate 用它完成接入域名解析、[`SdkClient`] 构造、凭证转发和 Region 注入。
/// 业务侧请继续使用各产品自己的 Client。
#[derive(Debug, Clone)]
pub struct CloudApiClient {
    inner: SdkClient,
    region: Option<Region>,
    region_binding: RegionBinding,
}

impl CloudApiClient {
    /// 按产品参数构造公共客户端。
    pub fn connect(options: CloudApiConnect) -> SdkResult<Self> {
        let endpoint = options
            .endpoint
            .unwrap_or_else(|| cloud_api_domain(options.service, &options.endpoint_region));
        let inner = SdkClient::builder()
            .maybe_region(options.endpoint_region)
            .maybe_credential(options.credential)
            .maybe_http_client(options.http_client)
            .client_name(options.client_name)
            .endpoint(endpoint)
            .maybe_http_profile(options.http_profile)
            .maybe_client_profile(options.client_profile)
            .build()?;

        Ok(Self {
            inner,
            region: options.business_region,
            region_binding: options.region_binding,
        })
    }

    /// 返回客户端绑定的业务 Region（若有）。
    pub fn region(&self) -> Option<&Region> {
        self.region.as_ref()
    }

    /// 返回底层 [`SdkClient`]。
    pub fn sdk_client(&self) -> &SdkClient {
        &self.inner
    }

    /// 热更新客户端凭证。
    pub fn set_credential(&self, credential: crate::Credential) -> SdkResult<()> {
        self.inner.set_credential(credential)
    }

    /// 获取共享凭证句柄的克隆。
    pub fn credential_handle(&self) -> Option<CredentialHandle> {
        self.inner.credential_handle()
    }

    /// 执行请求并解包业务数据。
    pub async fn execute<T, R>(&self, mut req: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        self.bind_region(&mut req);
        let base: BaseResponse<R> = self.inner.execute_raw(req).await?;
        base.into()
    }

    /// 执行无业务返回字段的请求。
    pub async fn execute_no_data<T>(&self, mut req: SdkRequest<T>) -> SdkResult<SdkResponse<()>>
    where
        T: Serialize + Send,
    {
        self.bind_region(&mut req);
        self.inner.execute_no_data(req).await
    }

    /// 执行流式请求，返回 [`EventStream`]。详见 [`SdkClient::execute_stream`]。
    pub async fn execute_stream<T, R>(&self, mut req: SdkRequest<T>) -> SdkResult<EventStream<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned,
    {
        self.bind_region(&mut req);
        self.inner.execute_stream(req).await
    }

    fn bind_region<T: Serialize>(&self, req: &mut SdkRequest<T>) {
        match self.region_binding {
            RegionBinding::Overwrite => {
                if let Some(region) = &self.region {
                    bind_request_region(req, region);
                }
            }
            RegionBinding::FillIfMissing => {
                if req.region().is_none() {
                    req.set_region(self.region.clone());
                }
            }
            RegionBinding::SdkClientDefault => {}
        }
    }
}

/// 将业务 [`Region`] 写入请求（对应公共参数 / `X-TC-Region`）。
pub fn bind_request_region<T: Serialize>(req: &mut SdkRequest<T>, region: &Region) {
    req.set_region(Some(region.clone()));
}

/// 校验接入域名，并去掉协议前缀和路径，只保留 `host[:port]`。
///
/// 域名非法时返回 [`SdkError::InvalidEndpoint`](crate::SdkError::InvalidEndpoint)。
pub fn normalize_endpoint(endpoint: &str) -> SdkResult<String> {
    crate::utils::get_host(endpoint)
}

/// 按服务名和地域拼接云 API 接入域名。
///
/// - `None`：就近接入 `{service}.tencentcloudapi.com`
/// - `Some(region)`：`{service}.{region}.tencentcloudapi.com`
pub fn cloud_api_domain(service: &str, region: &Option<Region>) -> String {
    match region {
        Some(region) => format!("{service}.{}.tencentcloudapi.com", region.as_str()),
        None => format!("{service}.tencentcloudapi.com"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SdkRequest;

    #[test]
    fn cloud_api_domain_nearby_and_regional() {
        assert_eq!(cloud_api_domain("cvm", &None), "cvm.tencentcloudapi.com");
        assert_eq!(
            cloud_api_domain("cvm", &Some(Region::Guangzhou)),
            "cvm.ap-guangzhou.tencentcloudapi.com"
        );
        assert_eq!(
            cloud_api_domain("kms", &Some(Region::ShanghaiFSI)),
            "kms.ap-shanghai-fsi.tencentcloudapi.com"
        );
    }

    #[test]
    fn bind_request_region_sets_business_region() {
        let mut req = SdkRequest::<()>::builder()
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .build();
        bind_request_region(&mut req, &Region::Guangzhou);
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn overwrite_binding_replaces_request_region() {
        let client = CloudApiClient::connect(CloudApiConnect {
            service: "cvm",
            client_name: "test".into(),
            credential: None,
            business_region: Some(Region::Guangzhou),
            endpoint_region: None,
            endpoint: Some("cvm.tencentcloudapi.com".into()),
            http_client: None,
            client_profile: None,
            http_profile: None,
            region_binding: RegionBinding::Overwrite,
        })
        .expect("client");

        let mut req = SdkRequest::<()>::builder()
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .region(Region::Shanghai)
            .build();
        client.bind_region(&mut req);
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn fill_if_missing_keeps_explicit_request_region() {
        let client = CloudApiClient::connect(CloudApiConnect {
            service: "teo",
            client_name: "test".into(),
            credential: None,
            business_region: Some(Region::Guangzhou),
            endpoint_region: Some(Region::Guangzhou),
            endpoint: Some("teo.tencentcloudapi.com".into()),
            http_client: None,
            client_profile: None,
            http_profile: None,
            region_binding: RegionBinding::FillIfMissing,
        })
        .expect("client");

        let mut req = SdkRequest::<()>::builder()
            .service("teo")
            .action("DescribeZones")
            .version("2022-09-01")
            .region(Region::Shanghai)
            .build();
        client.bind_region(&mut req);
        assert_eq!(
            req.region().as_ref().map(Region::as_str),
            Some("ap-shanghai")
        );

        let mut empty = SdkRequest::<()>::builder()
            .service("teo")
            .action("DescribeZones")
            .version("2022-09-01")
            .build();
        client.bind_region(&mut empty);
        assert_eq!(
            empty.region().as_ref().map(Region::as_str),
            Some("ap-guangzhou")
        );
    }

    #[test]
    fn sdk_client_default_leaves_request_region_unset() {
        let client = CloudApiClient::connect(CloudApiConnect {
            service: "captcha",
            client_name: "test".into(),
            credential: None,
            business_region: Some(Region::Guangzhou),
            endpoint_region: Some(Region::Guangzhou),
            endpoint: Some("captcha.tencentcloudapi.com".into()),
            http_client: None,
            client_profile: None,
            http_profile: None,
            region_binding: RegionBinding::SdkClientDefault,
        })
        .expect("client");

        let mut req = SdkRequest::<()>::builder()
            .service("captcha")
            .action("DescribeCaptchaAppIdInfo")
            .version("2019-07-22")
            .build();
        client.bind_region(&mut req);
        assert!(req.region().is_none());
    }
}
