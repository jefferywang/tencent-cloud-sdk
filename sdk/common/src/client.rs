use std::{
    error::Error as _,
    sync::{Arc, Mutex},
};

use bon::Builder;
use getset::Getters;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{
    BaseResponse, ClientProfile, Credential, CredentialHandle, EmptyData, HttpClientOptions,
    HttpProfile, IntoCredentialHandle, Region, SdkRequest, SdkResponse, SdkResult,
    backoff::{parse_retry_after, retry_delay},
    breaker::{RegionBreaker, breaker_backup_endpoint, is_breaker_success},
    build_http_client,
    error::{is_rate_limit_code, request_id_from_headers, request_id_from_response},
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
#[derive(Debug, Clone, Builder, Getters)]
#[getset(get = "pub(crate)")]
#[builder(finish_fn = build_internal, builder_type(doc {
    /// [`SdkClient`] 构建器。
    ///
    /// 通过 [`SdkClient::builder`] 创建。必填 `endpoint` 与 `client_name`。
    /// 未注入 `http_client` 时，[`build`](Self::build) 会按 [`HttpProfile::proxy`] 创建默认客户端。
    /// 注入自定义 `http_client` 时不要再设置 [`HttpProfile::proxy`]。
}))]
#[allow(dead_code)]
pub struct SdkClient {
    /// 默认区域(Region)：当请求未指定 region 时使用
    region: Option<Region>,

    /// http 客户端。
    ///
    /// 未显式注入时，在 `build()` 中根据 [`HttpProfile::proxy`] 构建。
    /// 注入自定义客户端后，proxy / TLS / 连接池由该客户端负责；此时再设置
    /// [`HttpProfile::proxy`] 会在 `build()` 返回 [`SdkError::InvalidParameter`]。
    /// 每次请求仍会应用 [`HttpProfile::req_timeout`]，并覆盖该客户端自身的 timeout。
    /// [`SdkClientBuilder::build`] 成功后该字段一定为 `Some`。
    http_client: Option<reqwest::Client>,

    #[builder(default)]
    http_profile: HttpProfile,

    #[builder(default)]
    client_profile: ClientProfile,

    /// 凭证槽。传入 [`Credential`] 时会自动包装为 [`CredentialHandle`]；免签名接口可省略。
    #[builder(with = |credential: impl IntoCredentialHandle| credential.into_credential_handle())]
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

    /// 地域熔断器。仅在 `disable_region_breaker = false` 时创建；克隆客户端共享同一状态。
    #[builder(skip)]
    region_breaker: Option<Arc<Mutex<RegionBreaker>>>,
}

/// 默认 reqwest HTTP 客户端。仅在 [`SdkClientBuilder::build`] 未注入 `http_client` 且未设置 proxy 时使用。
pub(crate) fn default_http_client() -> reqwest::Client {
    build_http_client(&HttpClientOptions::default()).unwrap_or_else(|_| reqwest::Client::new())
}

impl SdkClient {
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

    /// 获取当前生效凭证的快照（匿名客户端返回 `None`）。
    pub(crate) fn current_credential(&self) -> Option<Credential> {
        self.credential.as_ref().map(CredentialHandle::snapshot)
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

    /// 返回已初始化的 HTTP 客户端。
    ///
    /// [`SdkClientBuilder::build`] 成功后应始终存在；若缺失则返回错误，避免发送路径 panic。
    fn require_http_client(&self) -> SdkResult<&reqwest::Client> {
        self.http_client.as_ref().ok_or_else(|| {
            crate::SdkError::Unknown(
                "http_client is not initialized; construct SdkClient with SdkClientBuilder::build"
                    .into(),
            )
        })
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
        Ok(SdkResponse::new((), resp.request_id))
    }

    /// 执行请求（支持按 `ClientProfile` 配置进行网络/限流重试及 `backup_endpoint` 故障切换）
    ///
    /// 网络失败与 HTTP 5xx 仅在 payload 含非空 `ClientToken` 时按 `network_failure_max_retries` 重试。
    /// HTTP 429 与业务码 `RequestLimitExceeded*` 按限流配置重试；若响应带 `Retry-After`，优先按其等待。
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
        let retryable = payload_has_client_token(&body);
        let unsafe_retry = *self.client_profile.unsafe_retry_on_connection_failure();
        let mut retry = RetryState::default();
        let mut rate_limit_retries = 0u32;

        loop {
            let breaker_state = self.breaker_before_request();
            let current_endpoint =
                self.resolve_api_endpoint(request.service(), retry.using_backup, breaker_state);
            let send_endpoint = self
                .apigw_endpoint
                .as_deref()
                .unwrap_or(current_endpoint.as_str());

            let url = self.get_url_for(send_endpoint);
            let mut headers = self.get_auth_headers_for(&request, &body, &current_endpoint)?;
            if self.apigw_endpoint.is_some() {
                headers.insert(reqwest::header::HOST, send_endpoint.try_into()?);
            }
            if unsafe_retry {
                headers.insert("X-Idempotency-Key", "x".try_into()?);
            }

            #[cfg(feature = "tracing")]
            {
                let region = request.region().as_ref().or(self.region().as_ref());
                tracing::trace!(
                    url = %url,
                    endpoint = %current_endpoint,
                    send_endpoint = %send_endpoint,
                    using_backup = retry.using_backup,
                    region = ?region,
                    headers = ?crate::telemetry::redact_headers(&headers),
                    body = %crate::telemetry::body_log(Some("application/json"), &body),
                    "Cloud API 请求"
                );
            }

            let send_res = self
                .require_http_client()?
                .post(url)
                .headers(headers)
                .body(body.clone())
                .timeout(*self.http_profile.req_timeout())
                .send()
                .await;

            match send_res {
                Err(err) => {
                    self.breaker_after_request(
                        breaker_state.map(|(generation, _)| generation),
                        false,
                    );
                    if let Some(delay) = self.next_transport_retry_delay(
                        &err,
                        retryable,
                        unsafe_retry,
                        max_network_retries,
                        &mut retry,
                    ) {
                        #[cfg(feature = "tracing")]
                        tracing::warn!(
                            error = %err,
                            network_retries = retry.network_retries,
                            using_backup = retry.using_backup,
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
                    let headers = resp.headers().clone();
                    let retry_after = parse_retry_after(&headers);
                    let bytes = match resp.bytes().await {
                        Ok(b) => b,
                        Err(err) => {
                            self.breaker_after_request(
                                breaker_state.map(|(generation, _)| generation),
                                false,
                            );
                            if let Some(delay) = self.next_transport_retry_delay(
                                &err,
                                retryable,
                                unsafe_retry,
                                max_network_retries,
                                &mut retry,
                            ) {
                                #[cfg(feature = "tracing")]
                                tracing::warn!(
                                    error = %err,
                                    network_retries = retry.network_retries,
                                    using_backup = retry.using_backup,
                                    "Cloud API 读取响应体失败，准备重试"
                                );
                                tokio::time::sleep(delay).await;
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
                        self.breaker_after_request(
                            breaker_state.map(|(generation, _)| generation),
                            true,
                        );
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
                            tokio::time::sleep(delay).await;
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
                            breaker_state.map(|(generation, _)| generation),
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
                                using_backup = retry.using_backup,
                                retry_after_secs = retry_after.map(|d| d.as_secs()),
                                "Cloud API 服务端错误，准备重试"
                            );
                            tokio::time::sleep(delay).await;
                            continue;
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

                    let parsed: BaseResponse<R> =
                        serde_json::from_slice(&bytes).map_err(|err| {
                            crate::SdkError::json(err, request_id_from_response(&headers, &bytes))
                        })?;
                    if let Some(api_err) = parsed.response.error.as_ref()
                        && is_rate_limit_code(&api_err.code)
                        && rate_limit_retries < max_rate_limit_retries
                    {
                        self.breaker_after_request(
                            breaker_state.map(|(generation, _)| generation),
                            true,
                        );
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
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                    let breaker_ok = parsed.response.error.as_ref().is_none_or(|err| {
                        is_breaker_success(Some((
                            err.code.as_str(),
                            parsed.response.request_id.as_str(),
                        )))
                    });
                    self.breaker_after_request(
                        breaker_state.map(|(generation, _)| generation),
                        breaker_ok,
                    );
                    return Ok(parsed);
                }
            }
        }
    }

    fn breaker_before_request(&self) -> Option<(u64, bool)> {
        self.region_breaker.as_ref().map(|breaker| {
            breaker
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .before_request()
        })
    }

    fn breaker_after_request(&self, ticket: Option<u64>, success: bool) {
        if let (Some(breaker), Some(generation)) = (&self.region_breaker, ticket) {
            breaker
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .after_request(generation, success);
        }
    }

    fn resolve_api_endpoint(
        &self,
        service: &str,
        using_backup: bool,
        breaker_state: Option<(u64, bool)>,
    ) -> String {
        if breaker_state.is_some_and(|(_, open)| open) {
            return breaker_backup_endpoint(service, self.backup_endpoint.as_deref());
        }
        if using_backup {
            self.backup_endpoint
                .clone()
                .unwrap_or_else(|| self.endpoint.clone())
        } else {
            self.endpoint.clone()
        }
    }

    /// 传输层失败后的重试：`ClientToken` 请求走 `network_failure_max_retries`；
    /// 连接错误在开启 `unsafe_retry_on_connection_failure` 时可额外重试一次。
    /// 熔断关闭时，仍保留 `backup_endpoint` 的一次立即切换。
    fn next_transport_retry_delay(
        &self,
        err: &reqwest::Error,
        retryable: bool,
        unsafe_retry: bool,
        max_network_retries: u32,
        retry: &mut RetryState,
    ) -> Option<std::time::Duration> {
        let can_failover =
            self.region_breaker.is_none() && !retry.using_backup && self.backup_endpoint.is_some();
        let can_network_retry = retryable && retry.network_retries < max_network_retries;
        let can_unsafe_retry =
            unsafe_retry && is_connection_failure(err) && retry.unsafe_retries < 1;
        if can_network_retry || can_unsafe_retry || can_failover {
            if can_failover {
                retry.using_backup = true;
            }
            if can_unsafe_retry && !can_network_retry {
                retry.unsafe_retries += 1;
            }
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

    /// 5xx 仅在 `ClientToken` 请求上按 `network_failure_max_retries` 重试；
    /// 熔断关闭时，仍保留 `backup_endpoint` 的一次立即切换。
    fn next_server_error_retry_delay(
        &self,
        retryable: bool,
        max_network_retries: u32,
        retry_after: Option<std::time::Duration>,
        retry: &mut RetryState,
    ) -> Option<std::time::Duration> {
        let can_failover =
            self.region_breaker.is_none() && !retry.using_backup && self.backup_endpoint.is_some();
        let can_network_retry = retryable && retry.network_retries < max_network_retries;
        if can_network_retry || can_failover {
            if can_failover {
                retry.using_backup = true;
            }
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

#[derive(Default)]
struct RetryState {
    network_retries: u32,
    unsafe_retries: u32,
    using_backup: bool,
}

fn payload_has_client_token(body: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .as_object()
                .and_then(|obj| obj.get("ClientToken"))
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .map(|token| !token.is_empty())
        })
        .unwrap_or(false)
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
    /// 未注入 `http_client` 时，按 [`HttpProfile::proxy`] 创建默认客户端。
    /// 若同时注入自定义 `http_client` 并设置 `HttpProfile::proxy`，返回
    /// [`SdkError::InvalidParameter`](crate::SdkError::InvalidParameter)。
    /// 每次请求仍应用 [`HttpProfile::req_timeout`]，并覆盖自定义客户端自身的 timeout。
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

        if !*client.client_profile.disable_region_breaker() {
            client.region_breaker = Some(Arc::new(Mutex::new(RegionBreaker::default())));
        }

        // 自定义 http_client 建好后无法再改 proxy；同时设置会静默丢代理，因此直接拒绝。
        if client.http_client.is_some() && client.http_profile.proxy().is_some() {
            return Err(crate::SdkError::InvalidParameter {
                field: "http_profile.proxy".into(),
                message: "cannot be combined with a custom http_client; configure the proxy on the injected client".into(),
            });
        }

        // 若未显式注入 http_client，则按 http_profile.proxy 构建默认客户端。
        // 超时仍由每次请求上的 HttpProfile::req_timeout 施加，保持现有 JSON 默认行为。
        if client.http_client.is_none() {
            let built = if client.http_profile.proxy().is_some() {
                build_http_client(&HttpClientOptions {
                    proxy: client.http_profile.proxy().clone(),
                    ..HttpClientOptions::default()
                })?
            } else {
                default_http_client()
            };
            client.http_client = Some(built);
        }

        if client.http_client.is_none() {
            return Err(crate::SdkError::Unknown(
                "http_client is not initialized after SdkClientBuilder::build".into(),
            ));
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
            .http_profile(HttpProfile::builder().schema(Schema::Http).build())
            .endpoint(api.uri())
            .apigw_endpoint(gateway.uri())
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
    async fn test_network_retry_with_client_token() {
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
            .build();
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
                    .build(),
            )
            .endpoint(primary.uri())
            .backup_endpoint(backup.uri())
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

    #[tokio::test]
    async fn test_unsafe_retry_on_connection_failure() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        use crate::ClientProfile;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (first, _) = listener.accept().await.unwrap();
            drop(first);
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 1024];
            let _ = stream.read(&mut buf).await;
            let body = r#"{"Response":{"RequestId":"unsafe-ok","TotalCount":2}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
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
            b.current_credential().unwrap().secret_id(),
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
        assert_eq!(client.current_credential().unwrap().secret_id(), "id-1");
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

        #[derive(Debug, Serialize)]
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
            .build();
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

    #[test]
    fn custom_http_client_rejects_http_profile_proxy() {
        let err = SdkClient::builder()
            .endpoint("cvm.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .http_client(reqwest::Client::new())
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
            .http_client(reqwest::Client::new())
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
        assert!(client.http_client().is_some());
        assert!(client.require_http_client().is_ok());
    }

    #[test]
    fn require_http_client_returns_error_when_missing() {
        let mut client = SdkClient::builder()
            .endpoint("cvm.tencentcloudapi.com")
            .client_name(get_sdk_client_name!())
            .build()
            .expect("build");
        client.http_client = None;
        let err = client
            .require_http_client()
            .expect_err("missing http_client should be an error");
        assert!(matches!(err, SdkError::Unknown(_)));
    }
}
