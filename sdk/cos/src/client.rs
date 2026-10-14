use std::time::Duration;

use bytes::Bytes;
use reqwest::Response;
use serde::de::DeserializeOwned;
use tencent_cloud_common::Credential;
use url::Url;

use crate::{
    BaseUrl, CosConfig, CosError, CosRequest, CosResponse, CosResult, FromResponseHeaders, Region,
    helper::{simplify_object_key, url_encode_path},
};

/// COS 客户端 - SDK 核心入口
///
/// 通过 `CosClient::builder()` 构建，提供 Service、Bucket、Object 三层服务 API。
#[derive(Debug)]
pub struct CosClient {
    pub(crate) http_client: reqwest::Client,
    pub(crate) credential: Credential,
    pub(crate) base_url: BaseUrl,
    pub(crate) config: CosConfig,
}

/// CosClient 构建器
pub struct CosClientBuilder {
    credential: Option<Credential>,
    base_url: Option<BaseUrl>,
    config: CosConfig,
}

impl CosClientBuilder {
    /// 设置认证凭证
    pub fn credential(mut self, credential: Credential) -> Self {
        self.credential = Some(credential);
        self
    }

    /// 设置基础 URL
    pub fn base_url(mut self, base_url: BaseUrl) -> Self {
        self.base_url = Some(base_url);
        self
    }

    /// 设置配置
    pub fn config(mut self, config: CosConfig) -> Self {
        self.config = config;
        self
    }

    /// 设置是否启用 CRC64 校验
    pub fn enable_crc(mut self, enable: bool) -> Self {
        self.config.enable_crc = enable;
        self
    }

    /// 设置重试次数
    pub fn retry_count(mut self, count: u32) -> Self {
        self.config.retry_count = count;
        self
    }

    /// 设置请求超时
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.config.timeout = timeout;
        self
    }

    /// 设置签名有效期
    pub fn sign_expire(mut self, expire: std::time::Duration) -> Self {
        self.config.sign_expire = expire;
        self
    }

    /// 构建 CosClient
    pub fn build(self) -> CosResult<CosClient> {
        let credential = self
            .credential
            .ok_or_else(|| CosError::InvalidConfig("credential is required".into()))?;

        let base_url = self.base_url.unwrap_or_default();

        let http_client = reqwest::Client::builder()
            .timeout(self.config.timeout)
            .user_agent(&self.config.user_agent)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(CosError::Http)?;

        Ok(CosClient {
            http_client,
            credential,
            base_url,
            config: self.config,
        })
    }
}

impl CosClient {
    /// 创建 Builder
    pub fn builder() -> CosClientBuilder {
        CosClientBuilder {
            credential: None,
            base_url: None,
            config: CosConfig::default(),
        }
    }

    /// 获取 Service 服务
    pub fn service(&self) -> crate::service::ServiceService<'_> {
        crate::service::ServiceService { client: self }
    }

    /// 获取 Bucket 服务
    pub fn bucket(&self) -> crate::bucket::BucketService<'_> {
        crate::bucket::BucketService { client: self }
    }

    // 获取 Object 服务
    pub fn object(&self) -> crate::object::ObjectService<'_> {
        crate::object::ObjectService { client: self }
    }

    /// 获取 Bucket URL
    pub fn bucket_url(&self) -> CosResult<&str> {
        self.base_url
            .bucket_url
            .as_deref()
            .ok_or_else(|| CosError::InvalidConfig("bucket_url is not configured".into()))
    }

    /// 获取 Service URL
    pub fn service_url(&self) -> &str {
        self.base_url
            .service_url
            .as_deref()
            .unwrap_or("https://service.cos.myqcloud.com")
    }

    /// 获取 CI URL
    pub fn ci_url(&self) -> CosResult<&str> {
        self.base_url
            .ci_url
            .as_deref()
            .ok_or_else(|| CosError::InvalidConfig("ci_url is not configured".into()))
    }

    /// 获取 Fetch URL
    pub fn fetch_url(&self) -> CosResult<&str> {
        self.base_url
            .fetch_url
            .as_deref()
            .ok_or_else(|| CosError::InvalidConfig("fetch_url is not configured".into()))
    }

    /// 更新凭证（用于临时密钥刷新）
    ///
    /// **注意**：此方法仅更新当前实例的凭证。如果之前通过 `Clone` 创建了其他实例，
    /// 那些实例的凭证不会同步更新。如果需要多实例共享凭证，请在外部使用 `Arc<RwLock<Credential>>`。
    pub fn set_credential(&mut self, credential: Credential) {
        self.credential = credential;
    }

    /// 获取当前凭证的只读引用
    ///
    /// 返回 `(SecretID, SecretKey, SessionToken)`
    pub fn get_credential(&self) -> &Credential {
        &self.credential
    }

    /// 更新 Bucket URL
    pub fn set_bucket_url(&mut self, bucket_name: &str, region: Region, secure: bool) {
        let scheme = if secure { "https" } else { "http" };
        self.base_url.bucket_url = Some(format!(
            "{}://{}.cos.{}.myqcloud.com",
            scheme, bucket_name, region
        ));
    }

    /// 构建指向 Bucket 的完整 URL
    ///
    /// 如果启用了 `object_key_simplify_check`，会自动简化路径中的 `.` 和 `..`
    pub fn make_bucket_url(&self, path: &str) -> CosResult<Url> {
        let base = self.bucket_url()?;
        let clean_path = if self.config.object_key_simplify_check {
            simplify_object_key(path.trim_start_matches('/'))
        } else {
            path.trim_start_matches('/').to_string()
        };
        let encoded_path = url_encode_path(&clean_path);
        let url_str = format!("{}/{}", base, encoded_path);
        Ok(Url::parse(&url_str)?)
    }

    /// 获取对象的访问 URL（不带签名）
    ///
    /// 仅返回对象的完整 URL，不包含任何签名参数
    pub fn get_object_url(&self, key: &str) -> CosResult<String> {
        Ok(self.make_bucket_url(key)?.to_string())
    }

    /// 执行请求并将 XML 响应体解析为 `R`
    pub(crate) async fn execute<R: DeserializeOwned>(
        &self,
        req: CosRequest<'_>,
    ) -> CosResult<CosResponse<R>> {
        CosResponse::from_xml(self.send(&req).await?).await
    }

    /// 执行请求并返回原始响应体字节
    #[allow(dead_code)]
    pub(crate) async fn execute_bytes(&self, req: CosRequest<'_>) -> CosResult<CosResponse<Bytes>> {
        CosResponse::from_bytes(self.send(&req).await?).await
    }

    /// 执行无响应体的请求
    pub(crate) async fn execute_empty(&self, req: CosRequest<'_>) -> CosResult<CosResponse<()>> {
        CosResponse::from_empty(self.send(&req).await?).await
    }

    /// 执行流式请求（无响应体），消费请求且不重试。
    ///
    /// 用于 `stream` body 的请求（如流式文件上传）：请求体无法克隆重放，
    /// 因此只签名并发送一次，不进入 [`send`](Self::send) 的重试循环。
    pub(crate) async fn execute_empty_streaming(
        &self,
        req: CosRequest<'_>,
    ) -> CosResult<CosResponse<()>> {
        CosResponse::from_empty(self.send_streaming(req).await?).await
    }

    /// 执行请求并从响应头解析为 `R`（不读取响应体）
    pub(crate) async fn execute_headers<R: FromResponseHeaders>(
        &self,
        req: CosRequest<'_>,
    ) -> CosResult<CosResponse<R>> {
        CosResponse::from_headers(self.send(&req).await?).await
    }

    /// 发送请求（带重试）
    ///
    /// - 每次尝试都重新签名，防止长时间重试后签名过期
    /// - 网络错误与 5xx 响应会按指数退避重试，最多 `retry_count` 次
    /// - 最后一次的 5xx 响应原样返回，由 `CosResponse` 统一解析为 `CosError::Server`
    #[cfg_attr(
        feature = "tracing",
        tracing::instrument(
            name = "cos.send",
            skip_all,
            fields(method = %req.method, url = %req.url),
        )
    )]
    pub(crate) async fn send(&self, req: &CosRequest<'_>) -> CosResult<Response> {
        #[cfg(feature = "tracing")]
        {
            let content_type = req
                .headers
                .as_ref()
                .and_then(|h| h.get("content-type"))
                .and_then(|v| v.to_str().ok());
            tracing::trace!(
                query = ?req.query,
                headers = ?req.headers,
                body = %req
                    .body
                    .as_deref()
                    .map(|b| crate::telemetry::body_log(content_type, b))
                    .unwrap_or_else(|| "<none>".to_string()),
                "COS 请求"
            );
        }

        let mut attempt = 0;
        loop {
            let request = req.to_signed_request(&self.credential, self.config.sign_expire)?;
            let can_retry = attempt < self.config.retry_count;

            match self.http_client.execute(request).await {
                Ok(resp) if can_retry && resp.status().is_server_error() => {
                    #[cfg(feature = "tracing")]
                    tracing::warn!(
                        status = %resp.status(),
                        attempt,
                        "COS 服务端错误，准备重试"
                    );
                }
                Err(_e) if can_retry => {
                    #[cfg(feature = "tracing")]
                    tracing::warn!(error = %_e, attempt, "COS 请求失败，准备重试");
                }
                result => {
                    #[cfg(feature = "tracing")]
                    match &result {
                        Ok(resp) => tracing::debug!(status = %resp.status(), "COS 响应已返回"),
                        Err(e) => tracing::error!(error = %e, "COS 请求最终失败"),
                    }
                    return Ok(result?);
                }
            }

            attempt += 1;
            tokio::time::sleep(self.retry_delay(attempt)).await;
        }
    }

    /// 发送流式请求：只签名并发送一次，不重试。
    ///
    /// 流式 body（`reqwest::Body`）无法克隆重放，无法像 [`send`](Self::send) 那样在
    /// 重试循环中重新签名、重建请求，因此这里消费请求、单次发送。
    async fn send_streaming(&self, req: CosRequest<'_>) -> CosResult<Response> {
        #[cfg(feature = "tracing")]
        tracing::trace!(method = %req.method, url = %req.url, query = ?req.query, "COS 流式请求");

        let request = req.into_signed_request(&self.credential, self.config.sign_expire)?;
        let resp = self.http_client.execute(request).await?;

        #[cfg(feature = "tracing")]
        tracing::debug!(status = %resp.status(), "COS 流式响应已返回");

        Ok(resp)
    }

    /// 第 `attempt` 次重试前的等待时间：`retry_interval * 2^(attempt - 1)`
    fn retry_delay(&self, attempt: u32) -> Duration {
        self.config
            .retry_interval
            .saturating_mul(2u32.saturating_pow(attempt.saturating_sub(1)))
    }
}
