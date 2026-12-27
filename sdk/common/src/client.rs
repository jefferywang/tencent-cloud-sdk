use std::{
    error::Error as _,
    sync::{Arc, Mutex},
    time::Instant,
};

use bon::Builder;
use getset::Getters;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{
    BaseResponse, ClientProfile, Credential, CredentialHandle, EmptyData, EventStream, HttpClient,
    HttpClientOptions, HttpProfile, IntoCredentialHandle, Region, SdkRequest, SdkResponse,
    SdkResult,
    backoff::{cap_retry_delay, parse_retry_after, retry_delay},
    breaker::{BreakerTicket, RegionBreaker, breaker_backup_endpoint, is_breaker_success},
    error::{is_rate_limit_code, request_id_from_headers, request_id_from_response},
    shared_http_client,
    utils::get_host,
};

/// 带 TC3 签名的异步 HTTP 客户端。
///
/// # 凭证热更新
///
/// 构造时传入 [`Credential`] 或已有 [`CredentialHandle`]。客户端内部只保存 handle。
///
/// - [`Clone`] 后的客户端与原实例共享同一凭证槽
/// - [`credential_handle`](Self::credential_handle) 可取出 handle，注入其他 [`SdkClient`] 或产品 Client
/// - [`set_credential`](Self::set_credential) 写入新凭证后，所有共享该 handle 的客户端在后续请求中生效
/// - 签名时只读取一次快照，因此热更新不会让进行中的请求混用新旧 SecretId / SecretKey / Token
///
/// 两次分别传入 `Credential` 会得到两份独立 handle。需要同步刷新时，必须共享同一个 handle。
///
/// ```
/// use tencent_cloud_common::{Credential, SdkClient};
///
/// # fn demo() -> tencent_cloud_common::SdkResult<()> {
/// let client = SdkClient::builder()
///     .credential(Credential::new("AKIDold", "old-key"))
///     .endpoint("cvm.tencentcloudapi.com")
///     .client_name("SDK_RUST_DOC")
///     .build()?;
/// let cloned = client.clone();
///
/// client.set_credential(Credential::new("AKIDnew", "new-key"))?;
/// // `cloned` 的后续请求也会使用新凭证
/// # let _ = cloned;
/// # Ok(())
/// # }
/// ```
///
/// 匿名客户端（未设置凭证）没有 handle，调用 [`set_credential`](Self::set_credential)
/// 返回 [`SdkError::MissingCredential`](crate::SdkError::MissingCredential)。
#[derive(Debug, Clone, Getters)]
#[getset(get = "pub(crate)")]
pub struct SdkClient {
    /// 默认区域(Region)：当请求未指定 region 时使用
    region: Option<Region>,

    /// http 客户端。
    ///
    /// [`SdkClientBuilder::build`] 成功后始终可用。未显式注入时，按 [`HttpProfile::proxy`]
    /// 复用进程内共享客户端。注入自定义客户端后，proxy / TLS / 连接池由该客户端负责。
    /// 每次请求仍会应用 [`HttpProfile::req_timeout`]，并覆盖该客户端自身的 timeout。
    http_client: HttpClient,

    http_profile: HttpProfile,

    client_profile: ClientProfile,

    /// 凭证槽。传入 [`Credential`] 时会自动包装为 [`CredentialHandle`]；免签名接口可省略。
    credential: Option<CredentialHandle>,

    /// 请求地址(Request Endpoint)
    endpoint: String,

    client_name: String,

    /// 地域熔断器。仅在 `disable_region_breaker = false` 时创建；克隆客户端共享同一状态。
    region_breaker: Option<Arc<Mutex<RegionBreaker>>>,
}

/// [`SdkClient`] 构建中间态。`http_client` 仅在这一层保留 `Option`。
#[derive(Builder)]
#[builder(
    finish_fn = build_internal,
    start_fn(vis = "", name = builder_internal),
    builder_type(
        name = SdkClientBuilder,
        vis = "pub",
        doc {
            /// [`SdkClient`] 构建器。
            ///
            /// 通过 [`SdkClient::builder`] 创建。必填 `endpoint` 与 `client_name`。
            /// 未注入 `http_client` 时，[`build`](Self::build) 会按 [`HttpProfile::proxy`] 复用进程内共享客户端。
            /// 注入自定义 `http_client` 时不要再设置 [`HttpProfile::proxy`]。
        }
    )
)]
struct SdkClientInit {
    region: Option<Region>,
    http_client: Option<HttpClient>,
    #[builder(default)]
    http_profile: HttpProfile,
    #[builder(default)]
    client_profile: ClientProfile,
    #[builder(with = |credential: impl IntoCredentialHandle| credential.into_credential_handle())]
    credential: Option<CredentialHandle>,
    #[builder(into)]
    endpoint: String,
    #[builder(into)]
    client_name: String,
}

/// 默认 HTTP 客户端。仅在 [`SdkClientBuilder::build`] 未注入 `http_client` 且未设置 proxy 时使用。
///
/// 同一进程内的 JSON 客户端会复用这一份连接池。
pub(crate) fn default_http_client() -> HttpClient {
    shared_http_client(&HttpClientOptions::default()).unwrap_or_else(|_| HttpClient::new())
}

impl SdkClient {
    /// 创建 [`SdkClient`] 构建器。
    pub fn builder() -> SdkClientBuilder {
        SdkClientInit::builder_internal()
    }

    /// 获取共享凭证句柄的克隆（匿名客户端返回 `None`）。
    ///
    /// 把返回值交给另一个客户端的 builder 后，两边共用同一凭证槽。
    /// 之后任意一方 [`set_credential`](Self::set_credential)，另一方的后续请求也会使用新凭证。
    ///
    /// ```
    /// use tencent_cloud_common::{Credential, SdkClient};
    ///
    /// # fn demo() -> tencent_cloud_common::SdkResult<()> {
    /// let client = SdkClient::builder()
    ///     .credential(Credential::new("AKIDxxx", "xxx"))
    ///     .endpoint("cvm.tencentcloudapi.com")
    ///     .client_name("SDK_RUST_DOC")
    ///     .build()?;
    /// let handle = client.credential_handle().expect("handle");
    /// let other = SdkClient::builder()
    ///     .credential(handle)
    ///     .endpoint("sms.tencentcloudapi.com")
    ///     .client_name("SDK_RUST_DOC")
    ///     .build()?;
    /// # let _ = other;
    /// # Ok(())
    /// # }
    /// ```
    pub fn credential_handle(&self) -> Option<CredentialHandle> {
        self.credential.clone()
    }

    /// 读取可用于签名的凭证快照。
    ///
    /// 匿名客户端返回 `Ok(None)`。临时凭证已过期时返回
    /// [`SdkError::CredentialExpired`](crate::SdkError::CredentialExpired)。
    pub(crate) fn signing_credential(&self) -> SdkResult<Option<Credential>> {
        match &self.credential {
            None => Ok(None),
            Some(handle) => Ok(Some(handle.valid_snapshot()?)),
        }
    }

    /// 热更新客户端凭证；共享同一 [`CredentialHandle`] 的客户端会同步生效。
    ///
    /// 不需要 `&mut self`。[`Clone`] 得到的客户端、以及注入了同一 handle 的其他客户端，
    /// 都会在下一次签名时使用新凭证。适合刷新 STS 临时密钥。
    ///
    /// 匿名客户端没有凭证槽，返回 [`SdkError::MissingCredential`](crate::SdkError::MissingCredential)。
    ///
    /// ```
    /// use tencent_cloud_common::{Credential, SdkClient};
    ///
    /// # fn demo() -> tencent_cloud_common::SdkResult<()> {
    /// let client = SdkClient::builder()
    ///     .credential(Credential::new("AKIDold", "old-key"))
    ///     .endpoint("cvm.tencentcloudapi.com")
    ///     .client_name("SDK_RUST_DOC")
    ///     .build()?;
    /// client.set_credential(
    ///     Credential::builder()
    ///         .secret_id("AKIDtmp")
    ///         .secret_key("tmp-key")
    ///         .token("tmp-token")
    ///         .build(),
    /// )?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn set_credential(&self, credential: Credential) -> SdkResult<()> {
        let slot = self
            .credential
            .as_ref()
            .ok_or(crate::SdkError::MissingCredential)?;
        slot.replace(credential);
        Ok(())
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

    /// 执行无业务返回字段的请求。
    ///
    /// 成功响应仍可能包含 `RequestId` 等元数据，因此先按 [`EmptyData`] 解析，
    /// 再对外返回 [`SdkResponse<()>`]。
    pub async fn execute_no_data<T>(&self, request: SdkRequest<T>) -> SdkResult<SdkResponse<()>>
    where
        T: Serialize + Send,
    {
        let resp: SdkResponse<EmptyData> = self.execute(request).await?;
        let (_data, request_id) = resp.into_parts();
        Ok(SdkResponse::new((), request_id))
    }

    /// 执行请求并返回原始 [`BaseResponse`]。
    ///
    /// 这是高级接口。常规调用请使用 [`execute`](Self::execute) 或
    /// [`execute_no_data`](Self::execute_no_data)，由 SDK 把业务错误转成 [`SdkError`](crate::SdkError)。
    /// Captcha 等需要读取原始响应外壳的场景才使用本方法。
    ///
    /// 支持按 `ClientProfile` 配置进行网络/限流重试。
    ///
    /// 网络失败与 HTTP 5xx 仅在 [`SdkRequest::retryable`] 为 `true` 时按 `network_failure_max_retries` 重试。
    /// 产品 API 会在 payload 含非空 `ClientToken` 时打开该标记。
    /// 开启 [`ClientProfile::unsafe_retry_on_connection_failure`] 后，请求会带上
    /// `X-Idempotency-Key: x`，连接错误会立即重放一次，且不占用上述网络重试次数。
    /// HTTP 429 与业务码 `RequestLimitExceeded*` 按限流配置重试；若响应带 `Retry-After`，优先按其等待。
    /// 若设置了 [`ClientProfile::max_elapsed`]，重试等待受剩余预算限制，预算耗尽后返回最后一次错误。
    /// 地域熔断打开后，后续请求改写到 `backup_endpoint`；单次失败不会立刻切换备用地址。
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
        let body = encode_body(&request)?;
        let endpoint_override = request_endpoint(&request)?;

        let max_network_retries = *self.client_profile.network_failure_max_retries();
        let max_rate_limit_retries = *self.client_profile.rate_limit_exceeded_max_retries();
        let retryable = *request.retryable();
        let unsafe_retry = *self.client_profile.unsafe_retry_on_connection_failure();
        let mut retry = RetryState::default();
        let mut rate_limit_retries = 0u32;
        let started = Instant::now();
        let max_elapsed = *self.client_profile.max_elapsed();

        loop {
            let (breaker_ticket, current_endpoint) =
                self.begin_attempt(request.service(), endpoint_override.as_deref());
            let http_request = match self.build_http_request(&request, &body, &current_endpoint) {
                Ok(http_request) => http_request,
                Err(err) => {
                    self.breaker_abandon_request(breaker_ticket);
                    return Err(err);
                }
            };

            let send_res = http_request
                .timeout(*self.http_profile.req_timeout())
                .send()
                .await;

            match send_res {
                Err(err) => {
                    self.breaker_after_request(breaker_ticket, false);
                    if let Some(delay) = self.next_transport_retry_delay(
                        is_connection_failure(&err),
                        retryable,
                        unsafe_retry,
                        max_network_retries,
                        &mut retry,
                    ) {
                        #[cfg(feature = "tracing")]
                        tracing::warn!(
                            error = %err,
                            network_retries = retry.network_retries,
                            "Cloud API 请求失败，准备重试"
                        );
                        if !self.wait_before_retry(started, max_elapsed, delay).await {
                            return Err(crate::SdkError::http(err, None));
                        }
                        continue;
                    }
                    #[cfg(feature = "tracing")]
                    tracing::error!(error = %err, "Cloud API 请求最终失败");
                    return Err(crate::SdkError::http(err, None));
                }
                Ok(resp) => {
                    let status = resp.status();
                    let headers = resp.headers().clone();
                    let retry_after = parse_retry_after(&headers);
                    let bytes = match resp.bytes().await {
                        Ok(b) => b,
                        Err(err) => {
                            self.breaker_after_request(breaker_ticket, false);
                            if let Some(delay) = self.next_transport_retry_delay(
                                is_connection_failure(&err),
                                retryable,
                                unsafe_retry,
                                max_network_retries,
                                &mut retry,
                            ) {
                                #[cfg(feature = "tracing")]
                                tracing::warn!(
                                    error = %err,
                                    network_retries = retry.network_retries,
                                    "Cloud API 读取响应体失败，准备重试"
                                );
                                if !self.wait_before_retry(started, max_elapsed, delay).await {
                                    return Err(crate::SdkError::http(
                                        err,
                                        request_id_from_headers(&headers),
                                    ));
                                }
                                continue;
                            }
                            #[cfg(feature = "tracing")]
                            tracing::error!(error = %err, "Cloud API 读取响应体最终失败");
                            return Err(crate::SdkError::http(
                                err,
                                request_id_from_headers(&headers),
                            ));
                        }
                    };

                    #[cfg(feature = "tracing")]
                    tracing::debug!(
                        status = %status,
                        body = %crate::telemetry::body_log(Some("application/json"), &bytes),
                        "Cloud API 响应已返回"
                    );

                    if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
                        self.breaker_after_request(breaker_ticket, true);
                        if rate_limit_retries < max_rate_limit_retries {
                            let delay = retry_delay(
                                self.client_profile
                                    .rate_limit_exceeded_retry_duration()
                                    .delay(rate_limit_retries),
                                retry_after,
                            );
                            rate_limit_retries += 1;
                            #[cfg(feature = "tracing")]
                            tracing::warn!(
                                status = %status,
                                rate_limit_retries,
                                retry_after_secs = retry_after.map(|d| d.as_secs()),
                                "Cloud API 被限流，准备重试"
                            );
                            if !self.wait_before_retry(started, max_elapsed, delay).await {
                                return Err(crate::SdkError::http_status(
                                    status.as_u16(),
                                    String::from_utf8_lossy(&bytes).into_owned(),
                                    request_id_from_response(&headers, &bytes),
                                ));
                            }
                            continue;
                        }
                        return Err(crate::SdkError::http_status(
                            status.as_u16(),
                            String::from_utf8_lossy(&bytes).into_owned(),
                            request_id_from_response(&headers, &bytes),
                        ));
                    }

                    if !status.is_success() {
                        let api_error = parse_api_error(&bytes);
                        self.breaker_after_request(
                            breaker_ticket,
                            api_error
                                .as_ref()
                                .map(|(code, _, request_id)| {
                                    is_breaker_success(Some((code.as_str(), request_id.as_str())))
                                })
                                .unwrap_or(false),
                        );
                        if status.is_server_error()
                            && let Some(delay) = self.next_server_error_retry_delay(
                                retryable,
                                max_network_retries,
                                retry_after,
                                &mut retry,
                            )
                        {
                            #[cfg(feature = "tracing")]
                            tracing::warn!(
                                status = %status,
                                network_retries = retry.network_retries,
                                retry_after_secs = retry_after.map(|d| d.as_secs()),
                                "Cloud API 服务端错误，准备重试"
                            );
                            if self.wait_before_retry(started, max_elapsed, delay).await {
                                continue;
                            }
                        }
                        if let Some((code, message, request_id)) = api_error {
                            #[cfg(feature = "tracing")]
                            tracing::error!(
                                code = %code,
                                message = %message,
                                request_id = %request_id,
                                "Cloud API 返回业务错误"
                            );
                            return Err(crate::SdkError::ApiError {
                                code,
                                message,
                                request_id,
                            });
                        }
                        return Err(crate::SdkError::http_status(
                            status.as_u16(),
                            String::from_utf8_lossy(&bytes).into_owned(),
                            request_id_from_response(&headers, &bytes),
                        ));
                    }

                    let parsed: BaseResponse<R> = match serde_json::from_slice(&bytes) {
                        Ok(parsed) => parsed,
                        Err(err) => {
                            let request_id = request_id_from_response(&headers, &bytes);
                            self.breaker_after_request(breaker_ticket, request_id.is_some());
                            return Err(crate::SdkError::json(err, request_id));
                        }
                    };
                    if let Some(api_err) = parsed.response.error.as_ref()
                        && is_rate_limit_code(&api_err.code)
                        && rate_limit_retries < max_rate_limit_retries
                    {
                        self.breaker_after_request(breaker_ticket, true);
                        let delay = retry_delay(
                            self.client_profile
                                .rate_limit_exceeded_retry_duration()
                                .delay(rate_limit_retries),
                            retry_after,
                        );
                        rate_limit_retries += 1;
                        #[cfg(feature = "tracing")]
                        tracing::warn!(
                            code = %api_err.code,
                            rate_limit_retries,
                            "Cloud API 业务限流，准备重试"
                        );
                        if !self.wait_before_retry(started, max_elapsed, delay).await {
                            return Err(crate::SdkError::ApiError {
                                code: api_err.code.clone(),
                                message: api_err.message.clone(),
                                request_id: parsed.response.request_id.clone(),
                            });
                        }
                        continue;
                    }
                    let breaker_ok = parsed.response.error.as_ref().is_none_or(|err| {
                        is_breaker_success(Some((
                            err.code.as_str(),
                            parsed.response.request_id.as_str(),
                        )))
                    });
                    self.breaker_after_request(breaker_ticket, breaker_ok);
                    return Ok(parsed);
                }
            }
        }
    }

    /// 执行流式请求，返回逐条读取服务端事件的 [`EventStream`]。
    ///
    /// 用于以 SSE（`text/event-stream`）返回结果的接口。请求体中的流式开关由调用方设置。
    ///
    /// 与 [`execute`](Self::execute) 的差别：
    ///
    /// - [`HttpProfile::req_timeout`] 不限制整次请求的总时长，而是分别限制等待响应头的时间，
    ///   以及相邻两次收到数据的间隔
    /// - 重试规则相同，但只在流建立之前生效。开始返回数据后出错，会直接交给调用方，避免内容重复
    /// - 响应不是事件流时，按普通云 API 响应解析其中的错误
    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(
            name = "cloud_api.execute_stream",
            skip_all,
            fields(
                service = %request.service(),
                action = %request.action(),
                version = %request.version(),
            ),
        )
    )]
    pub async fn execute_stream<T, R>(&self, request: SdkRequest<T>) -> SdkResult<EventStream<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned,
    {
        let body = encode_body(&request)?;
        let endpoint_override = request_endpoint(&request)?;
        let timeout = *self.http_profile.req_timeout();
        let retryable = *request.retryable();
        let mut retry = RetryState::default();
        let mut rate_limit_retries = 0u32;
        let started = Instant::now();
        let max_elapsed = *self.client_profile.max_elapsed();

        loop {
            let (breaker_ticket, current_endpoint) =
                self.begin_attempt(request.service(), endpoint_override.as_deref());
            let http_request = match self.build_http_request(&request, &body, &current_endpoint) {
                Ok(http_request) => http_request,
                Err(err) => {
                    self.breaker_abandon_request(breaker_ticket);
                    return Err(err);
                }
            };

            // 覆盖注入客户端自带的总超时，流式响应由下面的分段计时控制。
            let send = http_request.timeout(STREAM_TOTAL_TIMEOUT).send();
            let failure = match tokio::time::timeout(timeout, send).await {
                Ok(Ok(resp)) if is_event_stream(&resp) => {
                    self.breaker_after_request(breaker_ticket, true);
                    #[cfg(feature = "tracing")]
                    tracing::debug!(status = %resp.status(), "Cloud API 流式响应已建立");
                    return Ok(EventStream::new(resp, timeout));
                }
                Ok(Ok(resp)) => {
                    let status = resp.status();
                    let headers = resp.headers().clone();
                    match tokio::time::timeout(timeout, resp.bytes()).await {
                        Ok(Ok(bytes)) => Ok((status, headers, bytes)),
                        Ok(Err(err)) => Err((
                            is_connection_failure(&err),
                            crate::SdkError::http(err, request_id_from_headers(&headers)),
                        )),
                        Err(err) => Err((
                            false,
                            crate::SdkError::elapsed(
                                "timed out reading response body",
                                err,
                                request_id_from_headers(&headers),
                            ),
                        )),
                    }
                }
                Ok(Err(err)) => Err((
                    is_connection_failure(&err),
                    crate::SdkError::http(err, None),
                )),
                Err(err) => Err((
                    false,
                    crate::SdkError::elapsed("timed out waiting for response headers", err, None),
                )),
            };

            let (err, delay) = match failure {
                Err((connection_failure, err)) => {
                    self.breaker_after_request(breaker_ticket, false);
                    let delay = self.next_transport_retry_delay(
                        connection_failure,
                        retryable,
                        *self.client_profile.unsafe_retry_on_connection_failure(),
                        *self.client_profile.network_failure_max_retries(),
                        &mut retry,
                    );
                    (err, delay)
                }
                Ok((status, headers, bytes)) => {
                    let err = non_stream_response_error(status, &headers, &bytes);
                    let rate_limited = match &err {
                        crate::SdkError::HttpStatus { status, .. } => *status == 429,
                        crate::SdkError::ApiError { code, .. } => {
                            status == reqwest::StatusCode::TOO_MANY_REQUESTS
                                || is_rate_limit_code(code)
                        }
                        _ => false,
                    };
                    let breaker_ok = rate_limited
                        || match &err {
                            crate::SdkError::ApiError {
                                code, request_id, ..
                            } => is_breaker_success(Some((code.as_str(), request_id.as_str()))),
                            _ => status.is_success() && err.request_id().is_some(),
                        };
                    self.breaker_after_request(breaker_ticket, breaker_ok);

                    let retry_after = parse_retry_after(&headers);
                    let delay = if rate_limited {
                        (rate_limit_retries
                            < *self.client_profile.rate_limit_exceeded_max_retries())
                        .then(|| {
                            let delay = retry_delay(
                                self.client_profile
                                    .rate_limit_exceeded_retry_duration()
                                    .delay(rate_limit_retries),
                                retry_after,
                            );
                            rate_limit_retries += 1;
                            delay
                        })
                    } else if status.is_server_error() {
                        self.next_server_error_retry_delay(
                            retryable,
                            *self.client_profile.network_failure_max_retries(),
                            retry_after,
                            &mut retry,
                        )
                    } else {
                        None
                    };
                    (err, delay)
                }
            };

            if let Some(delay) = delay {
                #[cfg(feature = "tracing")]
                tracing::warn!(error = %err, "Cloud API 流式请求失败，准备重试");
                if self.wait_before_retry(started, max_elapsed, delay).await {
                    continue;
                }
            }
            #[cfg(feature = "tracing")]
            tracing::error!(error = %err, "Cloud API 流式请求最终失败");
            return Err(err);
        }
    }

    /// 确定本次尝试使用的接入域名。请求自带域名时不参与地域熔断。
    fn begin_attempt(
        &self,
        service: &str,
        endpoint_override: Option<&str>,
    ) -> (Option<BreakerTicket>, String) {
        if let Some(endpoint) = endpoint_override {
            return (None, endpoint.to_owned());
        }
        let ticket = self.breaker_before_request();
        (ticket, self.resolve_api_endpoint(service, ticket))
    }

    /// 签名并构造 HTTP 请求。超时由调用方设置。
    fn build_http_request<T: Serialize>(
        &self,
        request: &SdkRequest<T>,
        body: &[u8],
        endpoint: &str,
    ) -> SdkResult<reqwest::RequestBuilder> {
        let send_endpoint = self
            .http_profile
            .apigw_endpoint()
            .as_deref()
            .unwrap_or(endpoint);
        let url = self.get_url_for(send_endpoint);
        let mut headers = self.get_auth_headers_for(request, body, endpoint)?;
        if self.http_profile.apigw_endpoint().is_some() {
            headers.insert(reqwest::header::HOST, send_endpoint.try_into()?);
        }
        if *self.client_profile.unsafe_retry_on_connection_failure() {
            insert_connection_replay_header(&mut headers);
        }

        #[cfg(feature = "tracing")]
        {
            let region = request.region().as_ref().or(self.region().as_ref());
            tracing::trace!(
                url = %url,
                endpoint = %endpoint,
                send_endpoint = %send_endpoint,
                region = ?region,
                headers = ?crate::telemetry::redact_headers(&headers),
                body = %crate::telemetry::body_log(Some(request.content_type()), body),
                "Cloud API 请求"
            );
        }

        Ok(self
            .http_client
            .inner()
            .post(url)
            .headers(headers)
            .body(body.to_vec()))
    }

    /// 在预算内等待下一次重试。预算耗尽时返回 `false`，调用方应结束本次调用。
    async fn wait_before_retry(
        &self,
        started: Instant,
        max_elapsed: Option<std::time::Duration>,
        delay: std::time::Duration,
    ) -> bool {
        let Some(delay) = cap_retry_delay(started, max_elapsed, delay) else {
            return false;
        };
        tokio::time::sleep(delay).await;
        cap_retry_delay(started, max_elapsed, std::time::Duration::ZERO).is_some()
    }

    fn breaker_before_request(&self) -> Option<BreakerTicket> {
        self.region_breaker.as_ref().map(|breaker| {
            breaker
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .before_request()
        })
    }

    fn breaker_after_request(&self, ticket: Option<BreakerTicket>, success: bool) {
        if let (Some(breaker), Some(ticket)) = (&self.region_breaker, ticket) {
            breaker
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .after_request(ticket, success);
        }
    }

    fn breaker_abandon_request(&self, ticket: Option<BreakerTicket>) {
        if let (Some(breaker), Some(ticket)) = (&self.region_breaker, ticket) {
            breaker
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .abandon_request(ticket);
        }
    }

    fn resolve_api_endpoint(&self, service: &str, breaker_ticket: Option<BreakerTicket>) -> String {
        if breaker_ticket.is_some_and(BreakerTicket::use_backup) {
            return breaker_backup_endpoint(
                service,
                self.client_profile.backup_endpoint().as_deref(),
            );
        }
        self.endpoint.clone()
    }

    /// 传输层失败后的重试：连接错误在开启 `unsafe_retry_on_connection_failure`
    /// 时立即重放一次；`retryable` 请求再按 `network_failure_max_retries` 退避重试。
    fn next_transport_retry_delay(
        &self,
        connection_failure: bool,
        retryable: bool,
        unsafe_retry: bool,
        max_network_retries: u32,
        retry: &mut RetryState,
    ) -> Option<std::time::Duration> {
        let can_unsafe_retry = unsafe_retry && connection_failure && retry.unsafe_retries < 1;
        if can_unsafe_retry {
            retry.unsafe_retries += 1;
            return Some(std::time::Duration::ZERO);
        }
        let can_network_retry = retryable && retry.network_retries < max_network_retries;
        if can_network_retry {
            let delay = self
                .client_profile
                .network_failure_retry_duration()
                .delay(retry.network_retries);
            retry.network_retries += 1;
            Some(delay)
        } else {
            None
        }
    }

    /// 5xx 仅在 `retryable` 请求上按 `network_failure_max_retries` 重试。
    fn next_server_error_retry_delay(
        &self,
        retryable: bool,
        max_network_retries: u32,
        retry_after: Option<std::time::Duration>,
        retry: &mut RetryState,
    ) -> Option<std::time::Duration> {
        let can_network_retry = retryable && retry.network_retries < max_network_retries;
        if can_network_retry {
            let delay = retry_delay(
                self.client_profile
                    .network_failure_retry_duration()
                    .delay(retry.network_retries),
                retry_after,
            );
            retry.network_retries += 1;
            Some(delay)
        } else {
            None
        }
    }
}

/// 流式请求的总超时上限。实际由等待响应头和读取间隔两段计时控制。
const STREAM_TOTAL_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(365 * 24 * 3600);

fn encode_body<T: Serialize>(request: &SdkRequest<T>) -> SdkResult<Vec<u8>> {
    Ok(match (request.raw_body(), request.payload()) {
        (Some(raw), _) => raw.data().to_vec(),
        (None, Some(payload)) => serde_json::to_vec(payload)?,
        (None, None) => b"{}".to_vec(),
    })
}

/// 读取请求单独指定的接入域名。
fn request_endpoint<T: Serialize>(request: &SdkRequest<T>) -> SdkResult<Option<String>> {
    request.endpoint().as_deref().map(get_host).transpose()
}

fn is_event_stream(resp: &reqwest::Response) -> bool {
    resp.status().is_success()
        && resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("text/event-stream"))
}

/// 流式请求收到普通响应时，转换成对应的错误。
fn non_stream_response_error(
    status: reqwest::StatusCode,
    headers: &reqwest::header::HeaderMap,
    bytes: &[u8],
) -> crate::SdkError {
    if let Some((code, message, request_id)) = parse_api_error(bytes) {
        return crate::SdkError::ApiError {
            code,
            message,
            request_id,
        };
    }
    let request_id = request_id_from_response(headers, bytes);
    if !status.is_success() {
        return crate::SdkError::http_status(
            status.as_u16(),
            String::from_utf8_lossy(bytes).into_owned(),
            request_id,
        );
    }
    crate::SdkError::Unknown(format!(
        "expected a text/event-stream response, got a non-stream response (RequestId: {})",
        request_id.as_deref().unwrap_or("unknown")
    ))
}

#[derive(Default)]
struct RetryState {
    network_retries: u32,
    unsafe_retries: u32,
}

/// 打开连接失败重放后写入的请求头。值固定，只表示这次 POST 允许在连接错误时重放。
const CONNECTION_REPLAY_HEADER: &str = "X-Idempotency-Key";
const CONNECTION_REPLAY_HEADER_VALUE: &str = "x";

fn insert_connection_replay_header(headers: &mut reqwest::header::HeaderMap) {
    headers.insert(
        CONNECTION_REPLAY_HEADER,
        reqwest::header::HeaderValue::from_static(CONNECTION_REPLAY_HEADER_VALUE),
    );
}

fn parse_api_error(bytes: &[u8]) -> Option<(String, String, String)> {
    let base = serde_json::from_slice::<BaseResponse<serde_json::Value>>(bytes).ok()?;
    let err = base.response.error?;
    Some((err.code, err.message, base.response.request_id))
}

fn is_connection_failure(err: &reqwest::Error) -> bool {
    if err.is_connect() {
        return true;
    }
    let mut source = err.source();
    while let Some(cause) = source {
        if looks_like_connection_failure(&cause.to_string()) {
            return true;
        }
        source = cause.source();
    }
    looks_like_connection_failure(&err.to_string())
}

fn looks_like_connection_failure(message: &str) -> bool {
    let message = message.to_ascii_lowercase();
    message.contains("connection reset")
        || message.contains("broken pipe")
        || message.contains("unexpected eof")
        || message.contains("connection closed")
        || message.contains("connection aborted")
        || message.contains("connection refused")
}

impl<S: sdk_client_builder::State> SdkClientBuilder<S> {
    /// 注入已有 [`CredentialHandle`]，便于多个客户端共享热更新。
    ///
    /// 与 [`credential`](Self::credential) 写入同一个槽。传入 handle 后，
    /// 对该客户端或其他共享方调用 `set_credential`，所有共享方都会看到新凭证。
    /// 若只是传入一份新的 [`Credential`]，则会创建独立句柄。
    pub fn credential_handle(
        self,
        handle: CredentialHandle,
    ) -> SdkClientBuilder<sdk_client_builder::SetCredential<S>>
    where
        S::Credential: sdk_client_builder::IsUnset,
    {
        self.credential(handle)
    }

    /// 可选注入已有 [`CredentialHandle`]。
    pub fn maybe_credential_handle(
        self,
        handle: Option<CredentialHandle>,
    ) -> SdkClientBuilder<sdk_client_builder::SetCredential<S>>
    where
        S::Credential: sdk_client_builder::IsUnset,
    {
        self.maybe_credential(handle)
    }
}

// 自定义 build：在 bon 的 build_internal 之后做后处理
impl<S: sdk_client_builder::IsComplete> SdkClientBuilder<S> {
    /// 构建 [`SdkClient`]。
    ///
    /// 未注入 `http_client` 时，按 [`HttpProfile::proxy`] 复用进程内共享客户端。
    /// 若同时注入自定义 `http_client` 并设置 `HttpProfile::proxy`，返回
    /// [`SdkError::InvalidParameter`](crate::SdkError::InvalidParameter)。
    /// 每次请求仍应用 [`HttpProfile::req_timeout`]，并覆盖自定义客户端自身的 timeout。
    pub fn build(self) -> SdkResult<SdkClient> {
        let init = self.build_internal();

        // 后处理：剥离 endpoint 的协议前缀
        let endpoint = get_host(&init.endpoint)?;
        let mut client_profile = init.client_profile;
        let mut http_profile = init.http_profile;
        client_profile.normalize_backup_endpoint()?;
        http_profile.normalize_apigw_endpoint()?;

        let region_breaker = if !*client_profile.disable_region_breaker() {
            Some(Arc::new(Mutex::new(RegionBreaker::default())))
        } else {
            None
        };

        // 自定义 http_client 建好后无法再改 proxy；同时设置会静默丢代理，因此直接拒绝。
        if init.http_client.is_some() && http_profile.proxy().is_some() {
            return Err(crate::SdkError::InvalidParameter {
                field: "http_profile.proxy".into(),
                message: "cannot be combined with a custom http_client; configure the proxy on the injected client".into(),
            });
        }

        // 若未显式注入 http_client，则按 http_profile.proxy 复用进程内共享客户端。
        // 超时仍由每次请求上的 HttpProfile::req_timeout 施加，保持现有 JSON 默认行为。
        let http_client = if let Some(http_client) = init.http_client {
            http_client
        } else if http_profile.proxy().is_some() {
            shared_http_client(&HttpClientOptions {
                proxy: http_profile.proxy().clone(),
                ..HttpClientOptions::default()
            })?
        } else {
            default_http_client()
        };

        Ok(SdkClient {
            region: init.region,
            http_client,
            http_profile,
            client_profile,
            credential: init.credential,
            endpoint,
            client_name: init.client_name,
            region_breaker,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde::{Deserialize, Serialize};
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use crate::{
        Credential, HttpClient, HttpClientOptions, HttpProfile, Schema, SdkClient, SdkError,
        SdkRequest, SdkResponse, SdkResult, get_sdk_client_name,
        http_transport::cached_http_client_id,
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
                Err(SdkError::HttpStatus { status: 500, body, request_id: None }) if body == "internal error"
            ),
            "expected HttpStatus 500, got: {result:?}"
        );
        assert!(result.as_ref().unwrap_err().is_retryable());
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
            matches!(
                result,
                Err(SdkError::HttpError { ref source, .. }) if source.is_timeout()
            ),
            "expected timeout error, got: {result:?}"
        );
        assert!(result.as_ref().unwrap_err().is_retryable());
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
        match &result {
            Err(SdkError::JsonError { source, request_id }) => {
                assert!(source.to_string().contains("TotalCount"));
                assert_eq!(request_id.as_deref(), Some("empty-request-id"));
            }
            other => panic!("expected JsonError mentioning TotalCount, got: {other:?}"),
        }
        assert_eq!(
            result.as_ref().unwrap_err().request_id(),
            Some("empty-request-id")
        );
        assert!(!result.as_ref().unwrap_err().is_retryable());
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

    /// 原始请求体：按原字节发送，并使用其内容类型与附加请求头
    #[tokio::test]
    async fn test_execute_raw_body_keeps_bytes_and_headers() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .and(wiremock::matchers::header(
                "content-type",
                "application/octet-stream",
            ))
            .and(wiremock::matchers::header("x-cls-topicid", "topic-1"))
            .and(wiremock::matchers::body_bytes(vec![0u8, 159, 146, 150]))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": { "RequestId": "raw-req-id", "TotalCount": 1 }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = build_client(&server.uri());
        let req: SdkRequest<EmptyPayload> = SdkRequest::builder()
            .service("cls")
            .action("UploadLog")
            .version("2020-10-16")
            .raw_body(
                crate::RawBody::new("application/octet-stream", [0u8, 159, 146, 150])
                    .with_header("X-CLS-TopicId", "topic-1"),
            )
            .build();
        let resp: SdkResponse<DemoResponse> = client.execute(req).await.expect("ok");
        assert_eq!(resp.request_id(), "raw-req-id");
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

    /// 熔断关闭时，单次 5xx 不会立刻切到 backup_endpoint。
    #[tokio::test]
    async fn test_backup_endpoint_not_used_when_breaker_disabled() {
        use crate::ClientProfile;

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
                    .backup_endpoint(backup.uri())
                    .build(),
            )
            .endpoint(primary.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        assert!(
            matches!(result, Err(SdkError::HttpStatus { status: 503, .. })),
            "expected HttpStatus 503 without backup failover, got: {result:?}"
        );
        assert_eq!(primary.received_requests().await.unwrap().len(), 1);
        assert_eq!(backup.received_requests().await.unwrap().len(), 0);
    }

    #[tokio::test]
    async fn test_execute_unsigned_payload_header() {
        use crate::ClientProfile;

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(header("X-TC-Content-SHA256", "UNSIGNED-PAYLOAD"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "unsigned-ok",
                    "TotalCount": 3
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
            .client_profile(ClientProfile::builder().unsigned_payload(true).build())
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.total_count, 3);
    }

    #[tokio::test]
    async fn test_execute_apigw_endpoint() {
        let api = MockServer::start().await;
        let gateway = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500).set_body_string("should not hit api host"))
            .mount(&api)
            .await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "apigw-ok",
                    "TotalCount": 4
                }
            })))
            .mount(&gateway)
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
                    .apigw_endpoint(gateway.uri())
                    .build(),
            )
            .endpoint(api.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.total_count, 4);
        assert_eq!(resp.request_id(), "apigw-ok");
    }

    #[tokio::test]
    async fn test_network_retry_requires_client_token() {
        use crate::{ClientProfile, constant_backoff};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_secs(2))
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
                    .req_timeout(Duration::from_millis(80))
                    .build(),
            )
            .client_profile(
                ClientProfile::builder()
                    .network_failure_max_retries(2)
                    .network_failure_retry_duration(constant_backoff(Duration::from_millis(1)))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        assert!(
            matches!(
                result,
                Err(SdkError::HttpError { ref source, .. }) if source.is_timeout()
            ),
            "expected timeout without retry, got: {result:?}"
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn json_client_token_without_retryable_flag_is_not_retried() {
        use crate::{ClientProfile, constant_backoff};

        #[derive(Debug, Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct TokenPayload {
            client_token: String,
        }

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_secs(2))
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
                    .req_timeout(Duration::from_millis(80))
                    .build(),
            )
            .client_profile(
                ClientProfile::builder()
                    .network_failure_max_retries(2)
                    .network_failure_retry_duration(constant_backoff(Duration::from_millis(1)))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let req = SdkRequest::builder()
            .service("cvm")
            .action("RunInstances")
            .version("2017-03-12")
            .payload(TokenPayload {
                client_token: "tok".into(),
            })
            .build();
        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(req).await;
        assert!(
            matches!(
                result,
                Err(SdkError::HttpError { ref source, .. }) if source.is_timeout()
            ),
            "expected timeout without retry, got: {result:?}"
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn test_network_retry_with_client_token() {
        use crate::{ClientProfile, constant_backoff};

        #[derive(Debug, Serialize, crate::GetClientToken)]
        #[serde(rename_all = "PascalCase")]
        struct TokenPayload {
            client_token: String,
        }

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(200))
                    .set_body_json(serde_json::json!({"Response": {"RequestId": "slow"}})),
            )
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "token-ok",
                    "TotalCount": 6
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
            .http_profile(
                HttpProfile::builder()
                    .schema(Schema::Http)
                    .req_timeout(Duration::from_millis(80))
                    .build(),
            )
            .client_profile(
                ClientProfile::builder()
                    .network_failure_max_retries(1)
                    .network_failure_retry_duration(constant_backoff(Duration::from_millis(1)))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let req = SdkRequest::builder()
            .service("cvm")
            .action("RunInstances")
            .version("2017-03-12")
            .payload(TokenPayload {
                client_token: "tok".into(),
            })
            .build()
            .with_client_token_retry();
        let resp: SdkResponse<DemoResponse> = client.execute(req).await.expect("ok");
        assert_eq!(resp.total_count, 6);
    }

    #[tokio::test]
    async fn test_region_breaker_switches_to_backup_after_failures() {
        use crate::ClientProfile;

        let primary = MockServer::start().await;
        let backup = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(503).set_body_string("primary down"))
            .mount(&primary)
            .await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "breaker-ok",
                    "TotalCount": 8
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
                    .disable_region_breaker(false)
                    .backup_endpoint(backup.uri())
                    .build(),
            )
            .endpoint(primary.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        for _ in 0..5 {
            let result: SdkResult<SdkResponse<DemoResponse>> =
                client.execute(build_request()).await;
            assert!(result.is_err());
        }
        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.total_count, 8);
        assert_eq!(resp.request_id(), "breaker-ok");
    }

    async fn read_http_request(stream: &mut tokio::net::TcpStream) -> String {
        use tokio::io::AsyncReadExt;

        let mut buf = Vec::new();
        let mut tmp = [0u8; 512];
        loop {
            let n = stream.read(&mut tmp).await.unwrap();
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&tmp[..n]);
            if buf.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn request_has_connection_replay_header(request: &str) -> bool {
        request
            .lines()
            .any(|line| line.eq_ignore_ascii_case("X-Idempotency-Key: x"))
    }

    #[tokio::test]
    async fn test_unsafe_retry_on_connection_failure() {
        use tokio::io::AsyncWriteExt;
        use tokio::net::TcpListener;
        use tokio::sync::oneshot;

        use crate::ClientProfile;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (seen_tx, seen_rx) = oneshot::channel();
        tokio::spawn(async move {
            let (mut first, _) = listener.accept().await.unwrap();
            let first_req = read_http_request(&mut first).await;
            drop(first);

            let (mut second, _) = listener.accept().await.unwrap();
            let second_req = read_http_request(&mut second).await;
            let body = r#"{"Response":{"RequestId":"unsafe-ok","TotalCount":2}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = second.write_all(resp.as_bytes()).await;
            let _ = seen_tx.send((first_req, second_req));
        });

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
                    .unsafe_retry_on_connection_failure(true)
                    .build(),
            )
            .endpoint(format!("http://{addr}"))
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.total_count, 2);
        assert_eq!(resp.request_id(), "unsafe-ok");

        let (first_req, second_req) = seen_rx.await.expect("server saw both requests");
        assert!(
            request_has_connection_replay_header(&first_req),
            "first request missing replay header: {first_req}"
        );
        assert!(
            request_has_connection_replay_header(&second_req),
            "replayed request missing replay header: {second_req}"
        );
    }

    #[tokio::test]
    async fn connection_failure_is_not_retried_when_unsafe_retry_disabled() {
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut first, _) = listener.accept().await.unwrap();
            let _ = read_http_request(&mut first).await;
            drop(first);
        });

        let client = SdkClient::builder()
            .credential(
                Credential::builder()
                    .secret_id("AKIDtest")
                    .secret_key("test")
                    .build(),
            )
            .http_profile(HttpProfile::builder().schema(Schema::Http).build())
            .endpoint(format!("http://{addr}"))
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        assert!(
            result.is_err(),
            "connection failure should not retry by default"
        );
    }

    #[tokio::test]
    async fn default_request_omits_connection_replay_header() {
        use tokio::io::AsyncWriteExt;
        use tokio::net::TcpListener;
        use tokio::sync::oneshot;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (seen_tx, seen_rx) = oneshot::channel();
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let req = read_http_request(&mut stream).await;
            let body = r#"{"Response":{"RequestId":"no-replay","TotalCount":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = seen_tx.send(req);
        });

        let client = SdkClient::builder()
            .credential(
                Credential::builder()
                    .secret_id("AKIDtest")
                    .secret_key("test")
                    .build(),
            )
            .http_profile(HttpProfile::builder().schema(Schema::Http).build())
            .endpoint(format!("http://{addr}"))
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.request_id(), "no-replay");
        let req = seen_rx.await.expect("server saw request");
        assert!(
            !request_has_connection_replay_header(&req),
            "default request should omit replay header: {req}"
        );
    }

    #[test]
    fn builder_accepts_shared_credential_handle() {
        let handle = Credential::new("id-1", "key-1").into_handle();
        let a = SdkClient::builder()
            .credential_handle(handle.clone())
            .endpoint("cvm.tencentcloudapi.com")
            .client_name("SDK_RUST_TEST")
            .build()
            .expect("build a");
        let b = SdkClient::builder()
            .credential_handle(handle)
            .endpoint("sms.tencentcloudapi.com")
            .client_name("SDK_RUST_TEST")
            .build()
            .expect("build b");

        a.set_credential(Credential::new("id-2", "key-2"))
            .expect("rotate");
        assert_eq!(
            b.credential_handle().unwrap().snapshot().secret_id(),
            "id-2",
            "共享句柄的客户端应看到热更新后的凭证"
        );
        assert!(
            a.credential_handle()
                .unwrap()
                .is_same_slot(&b.credential_handle().unwrap())
        );
    }

    #[test]
    fn builder_credential_accepts_owned_credential() {
        let client = SdkClient::builder()
            .credential(Credential::new("id-1", "key-1"))
            .endpoint("cvm.tencentcloudapi.com")
            .client_name("SDK_RUST_TEST")
            .build()
            .expect("build");
        assert_eq!(
            client.credential_handle().unwrap().snapshot().secret_id(),
            "id-1"
        );
    }

    #[test]
    fn anonymous_client_set_credential_returns_error() {
        let client = SdkClient::builder()
            .endpoint("sts.tencentcloudapi.com")
            .client_name("SDK_RUST_TEST")
            .build()
            .expect("anonymous");
        assert!(client.credential_handle().is_none());
        let err = client
            .set_credential(Credential::new("id", "key"))
            .unwrap_err();
        assert!(matches!(err, SdkError::MissingCredential));
    }

    #[tokio::test]
    async fn test_http_500_includes_request_id_from_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "rid-500",
                    "Error": {
                        "Code": "InternalError",
                        "Message": "boom"
                    }
                }
            })))
            .mount(&server)
            .await;

        let client = build_client(&server.uri());
        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        match result {
            Err(SdkError::ApiError {
                code, request_id, ..
            }) => {
                assert_eq!(code, "InternalError");
                assert_eq!(request_id, "rid-500");
            }
            other => panic!("expected ApiError, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_http_502_plain_body_keeps_header_request_id() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(502)
                    .insert_header("X-TC-RequestId", "rid-header")
                    .set_body_string("bad gateway"),
            )
            .mount(&server)
            .await;

        let client = build_client(&server.uri());
        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        match result {
            Err(err @ SdkError::HttpStatus { status: 502, .. }) => {
                assert_eq!(err.request_id(), Some("rid-header"));
                assert!(err.is_retryable());
            }
            other => panic!("expected HttpStatus 502, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_5xx_retry_requires_client_token() {
        use crate::{ClientProfile, constant_backoff};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(503).set_body_string("unavailable"))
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
                    .network_failure_max_retries(2)
                    .network_failure_retry_duration(constant_backoff(Duration::from_millis(1)))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        assert!(
            matches!(result, Err(SdkError::HttpStatus { status: 503, .. })),
            "expected HttpStatus 503, got: {result:?}"
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn test_5xx_retry_with_client_token() {
        use crate::{ClientProfile, constant_backoff};

        #[derive(Debug, Serialize, crate::GetClientToken)]
        #[serde(rename_all = "PascalCase")]
        struct TokenPayload {
            client_token: String,
        }

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(503).set_body_string("unavailable"))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "retry-ok",
                    "TotalCount": 11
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
                    .network_failure_max_retries(1)
                    .network_failure_retry_duration(constant_backoff(Duration::from_millis(1)))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let req = SdkRequest::builder()
            .service("cvm")
            .action("RunInstances")
            .version("2017-03-12")
            .payload(TokenPayload {
                client_token: "tok".into(),
            })
            .build()
            .with_client_token_retry();
        let resp: SdkResponse<DemoResponse> = client.execute(req).await.expect("ok");
        assert_eq!(resp.total_count, 11);
        assert_eq!(server.received_requests().await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn test_rate_limit_honors_retry_after() {
        use std::time::Instant;

        use crate::{ClientProfile, constant_backoff};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("Retry-After", "0")
                    .set_body_string("slow down"),
            )
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "after-429",
                    "TotalCount": 12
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
                    .rate_limit_exceeded_max_retries(1)
                    .rate_limit_exceeded_retry_duration(constant_backoff(Duration::from_secs(8)))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let started = Instant::now();
        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.total_count, 12);
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "Retry-After: 0 should skip the 8s configured backoff, elapsed={:?}",
            started.elapsed()
        );
    }

    #[tokio::test]
    async fn test_max_elapsed_stops_retry_after_wait() {
        use std::time::Instant;

        use crate::{ClientProfile, constant_backoff};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("Retry-After", "5")
                    .set_body_string("slow down"),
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
            .http_profile(HttpProfile::builder().schema(Schema::Http).build())
            .client_profile(
                ClientProfile::builder()
                    .rate_limit_exceeded_max_retries(3)
                    .rate_limit_exceeded_retry_duration(constant_backoff(Duration::from_secs(8)))
                    .max_elapsed(Duration::from_millis(80))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let started = Instant::now();
        let result: SdkResult<SdkResponse<DemoResponse>> = client.execute(build_request()).await;
        assert!(
            matches!(result, Err(SdkError::HttpStatus { status: 429, .. })),
            "expected 429 after budget exhausted, got: {result:?}"
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "max_elapsed should stop before the 5s Retry-After, elapsed={:?}",
            started.elapsed()
        );
    }

    #[tokio::test]
    async fn test_max_elapsed_does_not_abort_in_flight_request() {
        use crate::ClientProfile;

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(200))
                    .set_body_json(serde_json::json!({
                        "Response": {
                            "RequestId": "slow-ok",
                            "TotalCount": 13
                        }
                    })),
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
                    .req_timeout(Duration::from_secs(2))
                    .build(),
            )
            .client_profile(
                ClientProfile::builder()
                    .max_elapsed(Duration::from_millis(50))
                    .build(),
            )
            .endpoint(server.uri())
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");

        let resp: SdkResponse<DemoResponse> = client.execute(build_request()).await.expect("ok");
        assert_eq!(resp.total_count, 13);
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[test]
    fn custom_http_client_rejects_http_profile_proxy() {
        let err = SdkClient::builder()
            .endpoint("cvm.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .http_client(HttpClient::new())
            .http_profile(
                HttpProfile::builder()
                    .proxy("http://127.0.0.1:8080")
                    .build(),
            )
            .build()
            .unwrap_err();
        match err {
            SdkError::InvalidParameter { field, message } => {
                assert_eq!(field, "http_profile.proxy");
                assert!(message.contains("custom http_client"), "{message}");
            }
            other => panic!("expected InvalidParameter, got {other:?}"),
        }
    }

    #[test]
    fn http_profile_proxy_builds_default_client() {
        SdkClient::builder()
            .endpoint("cvm.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .http_profile(
                HttpProfile::builder()
                    .proxy("http://127.0.0.1:8080")
                    .build(),
            )
            .build()
            .expect("proxy without custom client should build");
    }

    #[test]
    fn custom_http_client_without_proxy_builds() {
        SdkClient::builder()
            .endpoint("cvm.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .http_client(HttpClient::new())
            .build()
            .expect("custom client without proxy should build");
    }

    #[test]
    fn build_initializes_http_client() {
        let client = SdkClient::builder()
            .endpoint("cvm.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");
        let _ = client.http_client();
    }

    #[test]
    fn default_clients_share_process_http_pool() {
        SdkClient::builder()
            .endpoint("cvm.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .build()
            .expect("first client");
        let first = cached_http_client_id(&HttpClientOptions::default())
            .expect("default JSON client should be cached");
        SdkClient::builder()
            .endpoint("sms.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .build()
            .expect("second client");
        let second = cached_http_client_id(&HttpClientOptions::default())
            .expect("default JSON client should stay cached");
        assert_eq!(first, second);
    }

    #[test]
    fn proxy_clients_share_http_pool_by_proxy_url() {
        let proxy = "http://127.0.0.1:18080";
        let options = HttpClientOptions {
            proxy: Some(proxy.into()),
            ..HttpClientOptions::default()
        };
        SdkClient::builder()
            .endpoint("cvm.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .http_profile(HttpProfile::builder().proxy(proxy).build())
            .build()
            .expect("first proxy client");
        let first = cached_http_client_id(&options).expect("proxy client should be cached");
        SdkClient::builder()
            .endpoint("sms.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .http_profile(HttpProfile::builder().proxy(proxy).build())
            .build()
            .expect("second proxy client");
        let second = cached_http_client_id(&options).expect("proxy client should stay cached");
        assert_eq!(first, second);
        assert_ne!(
            first,
            cached_http_client_id(&HttpClientOptions::default()).unwrap_or(0)
        );
    }
}
