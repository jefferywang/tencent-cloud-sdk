use std::sync::{Arc, RwLock};

use bon::Builder;
use getset::Getters;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{
    BaseResponse, ClientProfile, Credential, CredentialHandle, HttpProfile, Region, SdkRequest,
    SdkResponse, SdkResult, utils::get_host,
};

/// 客户端(Client)
#[derive(Debug, Clone, Builder, Getters)]
#[getset(get = "pub(crate)")]
#[builder(finish_fn = build_internal)]
#[allow(dead_code)]
pub struct SdkClient {
    /// 默认区域(Region)：当请求未指定 region 时使用
    region: Option<Region>,

    /// http 客户端（未显式注入时在 `build()` 中根据 `http_profile.proxy` 构建）
    http_client: Option<reqwest::Client>,

    #[builder(default)]
    http_profile: HttpProfile,

    #[builder(default)]
    client_profile: ClientProfile,

    /// 腾讯云 AK/SK（免签名接口可省略；支持通过 [`CredentialHandle`] 共享热更新）
    #[builder(with = |credential: Credential| Arc::new(RwLock::new(credential)))]
    credential: Option<CredentialHandle>,

    /// 请求地址(Request Endpoint)
    #[builder(into)]
    endpoint: String,

    /// 备份地址(Backup Endpoint)
    backup_endpoint: Option<String>,

    /// API 网关地址(API Gateway Endpoint)
    apigw_endpoint: Option<String>,

    #[builder(into)]
    client_name: String,
}

/// 默认 reqwest HTTP 客户端
pub fn default_http_client() -> reqwest::Client {
    reqwest::Client::new()
}

impl SdkClient {
    /// 获取共享凭证句柄的克隆（匿名客户端返回 `None`）。
    pub fn credential_handle(&self) -> Option<CredentialHandle> {
        self.credential.as_ref().map(Arc::clone)
    }

    /// 获取当前生效凭证的快照（匿名客户端返回 `None`）。
    pub(crate) fn current_credential(&self) -> Option<Credential> {
        self.credential.as_ref().map(|slot| {
            slot.read()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .clone()
        })
    }

    /// 热更新客户端凭证；共享同一 [`CredentialHandle`] 的客户端会同步生效。
    pub fn set_credential(&self, credential: Credential) {
        if let Some(slot) = &self.credential {
            let mut guard = slot
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *guard = credential;
        }
    }

    /// 执行请求
    pub async fn execute<T, R>(&self, request: SdkRequest<T>) -> SdkResult<SdkResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        let res = self.execute_raw(request).await?;

        res.into()
    }

    /// 执行请求（支持按 `ClientProfile` 配置进行网络/限流重试及 `backup_endpoint` 故障切换）
    ///
    /// 启用 feature `tracing` 时，会在本方法产生 span，并对请求头脱敏、对 JSON body 做预览记录。
    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(
            name = "cloud_api.execute",
            skip_all,
            fields(
                service = %request.service(),
                action = %request.action(),
                version = %request.version(),
            ),
        )
    )]
    pub async fn execute_raw<T, R>(&self, request: SdkRequest<T>) -> SdkResult<BaseResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        let body = match request.payload() {
            Some(payload) => serde_json::to_vec(payload)?,
            None => b"{}".to_vec(),
        };

        let max_network_retries = *self.client_profile.network_failure_max_retries();
        let max_rate_limit_retries = *self.client_profile.rate_limit_exceeded_max_retries();
        let mut network_retries = 0u32;
        let mut rate_limit_retries = 0u32;
        let mut using_backup = false;

        loop {
            let current_endpoint = if using_backup {
                self.backup_endpoint
                    .as_deref()
                    .unwrap_or(self.endpoint.as_str())
            } else {
                self.endpoint.as_str()
            };

            let url = self.get_url_for(current_endpoint);
            let headers = self.get_auth_headers_for(&request, &body, current_endpoint)?;

            #[cfg(feature = "tracing")]
            {
                let region = request.region().as_ref().or(self.region().as_ref());
                tracing::trace!(
                    url = %url,
                    endpoint = %current_endpoint,
                    using_backup,
                    region = ?region,
                    headers = ?crate::telemetry::redact_headers(&headers),
                    body = %crate::telemetry::body_log(Some("application/json"), &body),
                    "Cloud API 请求"
                );
            }

            let send_res = self
                .http_client
                .as_ref()
                .expect("http_client initialized in SdkClientBuilder::build")
                .post(url)
                .headers(headers)
                .body(body.clone())
                .timeout(*self.http_profile.req_timeout())
                .send()
                .await;

            match send_res {
                Err(err) => {
                    if let Some(delay) = self.next_network_retry_delay(
                        &mut network_retries,
                        max_network_retries,
                        &mut using_backup,
                    ) {
                        #[cfg(feature = "tracing")]
                        tracing::warn!(
                            error = %err,
                            network_retries,
                            using_backup,
                            "Cloud API 请求失败，准备重试"
                        );
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                    #[cfg(feature = "tracing")]
                    tracing::error!(error = %err, "Cloud API 请求最终失败");
                    return Err(err.into());
                }
                Ok(resp) => {
                    let status = resp.status();
                    let bytes = match resp.bytes().await {
                        Ok(b) => b,
                        Err(err) => {
                            if let Some(delay) = self.next_network_retry_delay(
                                &mut network_retries,
                                max_network_retries,
                                &mut using_backup,
                            ) {
                                #[cfg(feature = "tracing")]
                                tracing::warn!(
                                    error = %err,
                                    network_retries,
                                    using_backup,
                                    "Cloud API 读取响应体失败，准备重试"
                                );
                                tokio::time::sleep(delay).await;
                                continue;
                            }
                            #[cfg(feature = "tracing")]
                            tracing::error!(error = %err, "Cloud API 读取响应体最终失败");
                            return Err(err.into());
                        }
                    };

                    #[cfg(feature = "tracing")]
                    tracing::debug!(
                        status = %status,
                        body = %crate::telemetry::body_log(Some("application/json"), &bytes),
                        "Cloud API 响应已返回"
                    );

                    if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
                        if rate_limit_retries < max_rate_limit_retries {
                            let delay = self
                                .client_profile
                                .rate_limit_exceeded_retry_duration()
                                .delay(rate_limit_retries);
                            rate_limit_retries += 1;
                            #[cfg(feature = "tracing")]
                            tracing::warn!(
                                status = %status,
                                rate_limit_retries,
                                "Cloud API 被限流，准备重试"
                            );
                            tokio::time::sleep(delay).await;
                            continue;
                        }
                        return Err(crate::SdkError::HttpStatus {
                            status: status.as_u16(),
                            body: String::from_utf8_lossy(&bytes).into_owned(),
                        });
                    }

                    if !status.is_success() {
                        if status.is_server_error()
                            && let Some(delay) = self.next_network_retry_delay(
                                &mut network_retries,
                                max_network_retries,
                                &mut using_backup,
                            )
                        {
                            #[cfg(feature = "tracing")]
                            tracing::warn!(
                                status = %status,
                                network_retries,
                                using_backup,
                                "Cloud API 服务端错误，准备重试"
                            );
                            tokio::time::sleep(delay).await;
                            continue;
                        }
                        if let Ok(base) =
                            serde_json::from_slice::<BaseResponse<serde_json::Value>>(&bytes)
                            && let Some(api_err) = base.response.error
                        {
                            #[cfg(feature = "tracing")]
                            tracing::error!(
                                code = %api_err.code,
                                message = %api_err.message,
                                request_id = %base.response.request_id,
                                "Cloud API 返回业务错误"
                            );
                            return Err(crate::SdkError::ApiError {
                                code: api_err.code,
                                message: api_err.message,
                                request_id: base.response.request_id,
                            });
                        }
                        return Err(crate::SdkError::HttpStatus {
                            status: status.as_u16(),
                            body: String::from_utf8_lossy(&bytes).into_owned(),
                        });
                    }

                    let parsed: BaseResponse<R> = serde_json::from_slice(&bytes)?;
                    if let Some(api_err) = parsed.response.error.as_ref()
                        && is_rate_limit_code(&api_err.code)
                        && rate_limit_retries < max_rate_limit_retries
                    {
                        let delay = self
                            .client_profile
                            .rate_limit_exceeded_retry_duration()
                            .delay(rate_limit_retries);
                        rate_limit_retries += 1;
                        #[cfg(feature = "tracing")]
                        tracing::warn!(
                            code = %api_err.code,
                            rate_limit_retries,
                            "Cloud API 业务限流，准备重试"
                        );
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                    return Ok(parsed);
                }
            }
        }
    }

    /// 计算下一次网络/5xx 重试延迟；若配置了 `backup_endpoint` 且尚未切换，则在故障时自动切换。
    fn next_network_retry_delay(
        &self,
        network_retries: &mut u32,
        max_network_retries: u32,
        using_backup: &mut bool,
    ) -> Option<std::time::Duration> {
        let can_failover = !*using_backup && self.backup_endpoint.is_some();
        if *network_retries < max_network_retries || can_failover {
            if can_failover {
                *using_backup = true;
            }
            let delay = self
                .client_profile
                .network_failure_retry_duration()
                .delay(*network_retries);
            *network_retries += 1;
            Some(delay)
        } else {
            None
        }
    }
}

fn is_rate_limit_code(code: &str) -> bool {
    code == "RequestLimitExceeded" || code.starts_with("RequestLimitExceeded.")
}

// 自定义 build：在 bon 的 build_internal 之后做后处理
impl<S: sdk_client_builder::IsComplete> SdkClientBuilder<S> {
    pub fn build(self) -> SdkResult<SdkClient> {
        let mut client = self.build_internal();

        // 后处理：剥离 endpoint 的协议前缀
        client.endpoint = get_host(&client.endpoint)?;
        if let Some(backup) = client.backup_endpoint.as_mut() {
            *backup = get_host(backup)?;
        }
        if let Some(apigw) = client.apigw_endpoint.as_mut() {
            *apigw = get_host(apigw)?;
        }

        // 若未显式注入 http_client，则按 http_profile.proxy 构建默认客户端
        if client.http_client.is_none() {
            let built = if let Some(proxy_url) = client.http_profile.proxy() {
                reqwest::Client::builder()
                    .proxy(reqwest::Proxy::all(proxy_url)?)
                    .build()?
            } else {
                default_http_client()
            };
            client.http_client = Some(built);
        }

        Ok(client)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde::{Deserialize, Serialize};
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use crate::{
        Credential, HttpProfile, Schema, SdkClient, SdkError, SdkRequest, SdkResponse, SdkResult,
        get_sdk_client_name,
    };

    #[derive(Debug, Serialize)]
    #[serde(rename_all = "PascalCase")]
    struct EmptyPayload {}

    #[derive(Debug, Deserialize, PartialEq)]
    #[serde(rename_all = "PascalCase")]
    struct DemoResponse {
        total_count: u32,
    }

    /// 构造一个指向 mock server 的 SdkClient
    fn build_client(server_uri: &str) -> SdkClient {
        SdkClient::builder()
            .credential(
                Credential::builder()
                    .secret_id("AKIDtest")
                    .secret_key("test-secret-key")
                    .build(),
            )
            // mock server 是 HTTP，不是 HTTPS
            .http_profile(HttpProfile::builder().schema(Schema::Http).build())
            .endpoint(server_uri)
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build")
    }

    fn build_request() -> SdkRequest<EmptyPayload> {
        SdkRequest::builder()
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .payload(EmptyPayload {})
            .build()
    }

    /// 场景 1：成功返回业务数据
    #[tokio::test]
    async fn test_execute_success() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/"))
            .and(header("X-TC-Action", "DescribeRegions"))
            .and(header("X-TC-Version", "2017-03-12"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "test-request-id",
                    "TotalCount": 5
                }
            })))
            .mount(&server)
            .await;

        let client = build_client(&server.uri());
        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");

        assert_eq!(resp.total_count, 5);
    }

    /// 场景 2：API 返回业务错误（200 + Error 字段）
    #[tokio::test]
    async fn test_execute_api_error() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "err-request-id",
                    "Error": {
                        "Code": "AuthFailure.SignatureFailure",
                        "Message": "签名错误"
                    }
                }
            })))
            .mount(&server)
            .await;

        let client = build_client(&server.uri());
        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;

        match result {
            Err(SdkError::ApiError {
                code,
                message,
                request_id,
            }) => {
                assert_eq!(code, "AuthFailure.SignatureFailure");
                assert_eq!(message, "签名错误");
                assert_eq!(request_id, "err-request-id");
            }
            other => panic!("expected ApiError, got: {other:?}"),
        }
    }

    /// 场景 3：HTTP 500（非法 JSON 响应体）
    #[tokio::test]
    async fn test_execute_http_500() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500).set_body_string("internal error"))
            .mount(&server)
            .await;

        let client = build_client(&server.uri());
        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;

        assert!(
            matches!(
                &result,
                Err(SdkError::HttpStatus { status: 500, body }) if body == "internal error"
            ),
            "expected HttpStatus 500, got: {result:?}"
        );
    }

    /// 场景 4：请求超时
    #[tokio::test]
    async fn test_execute_timeout() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_secs(3))
                    .set_body_json(serde_json::json!({"Response": {"RequestId": "x"}})),
            )
            .mount(&server)
            .await;

        let client = SdkClient::builder()
            .credential(
                Credential::builder()
                    .secret_id("AKIDtest")
                    .secret_key("test")
                    .build(),
            )
            .http_profile(
                HttpProfile::builder()
                    .schema(Schema::Http)
                    .req_timeout(Duration::from_millis(100))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        assert!(
            matches!(result, Err(SdkError::HttpError(ref e)) if e.is_timeout()),
            "expected timeout error, got: {result:?}"
        );
    }

    /// 场景 5：响应缺失业务必填字段，保留真实 serde_json::Error（不再吞错）
    #[tokio::test]
    async fn test_execute_empty_response() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "empty-request-id"
                }
            })))
            .mount(&server)
            .await;

        let client = build_client(&server.uri());
        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        assert!(
            matches!(result, Err(SdkError::JsonError(ref e)) if e.to_string().contains("TotalCount")),
            "expected JsonError mentioning TotalCount, got: {result:?}"
        );
    }

    /// 场景 6：payload 为 None 时发送 `{}` 而非 `null`
    #[tokio::test]
    async fn test_execute_none_payload_sends_empty_object() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .and(wiremock::matchers::body_string("{}"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "none-payload-req-id",
                    "TotalCount": 1
                }
            })))
            .mount(&server)
            .await;

        let client = build_client(&server.uri());
        let req: SdkRequest<EmptyPayload> = SdkRequest::builder()
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .build();
        let resp: SdkResponse<DemoResponse> = client.execute(req).await.expect("ok");
        assert_eq!(resp.total_count, 1);
    }

    /// 场景 7：限流错误（RequestLimitExceeded）按 ClientProfile 配置自动重试成功
    #[tokio::test]
    async fn test_execute_rate_limit_retry_succeeds() {
        use crate::{ClientProfile, constant_backoff};

        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "rl-1",
                    "Error": {
                        "Code": "RequestLimitExceeded",
                        "Message": "rate limit"
                    }
                }
            })))
            .up_to_n_times(1)
            .mount(&server)
            .await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "rl-2",
                    "TotalCount": 7
                }
            })))
            .mount(&server)
            .await;

        let client = SdkClient::builder()
            .credential(
                Credential::builder()
                    .secret_id("AKIDtest")
                    .secret_key("test")
                    .build(),
            )
            .http_profile(HttpProfile::builder().schema(Schema::Http).build())
            .client_profile(
                ClientProfile::builder()
                    .rate_limit_exceeded_max_retries(2)
                    .rate_limit_exceeded_retry_duration(constant_backoff(Duration::from_millis(1)))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.total_count, 7);
        assert_eq!(resp.request_id(), "rl-2");
    }

    /// 场景 8：主节点 503 时自动切换到 backup_endpoint 并成功返回
    #[tokio::test]
    async fn test_execute_backup_endpoint_failover() {
        use crate::{ClientProfile, constant_backoff};

        let primary = MockServer::start().await;
        let backup = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(503).set_body_string("primary down"))
            .mount(&primary)
            .await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "backup-ok",
                    "TotalCount": 9
                }
            })))
            .mount(&backup)
            .await;

        let client = SdkClient::builder()
            .credential(
                Credential::builder()
                    .secret_id("AKIDtest")
                    .secret_key("test")
                    .build(),
            )
            .http_profile(HttpProfile::builder().schema(Schema::Http).build())
            .client_profile(
                ClientProfile::builder()
                    .network_failure_retry_duration(constant_backoff(Duration::from_millis(1)))
                    .build(),
            )
            .endpoint(primary.uri())
            .backup_endpoint(backup.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.total_count, 9);
        assert_eq!(resp.request_id(), "backup-ok");
    }
}
