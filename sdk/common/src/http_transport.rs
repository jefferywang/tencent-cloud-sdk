use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::Duration,
};

/// SDK 使用的 HTTP 客户端包装。
///
/// 产品 builder 通过本类型注入自定义连接池。默认客户端由
/// [`build_http_client`] / [`shared_http_client`] 构造。
/// 超时、代理和 User-Agent 通过 [`HttpClientOptions`] 配置。
#[derive(Clone, Debug)]
pub struct HttpClient {
    inner: reqwest::Client,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient {
    /// 使用默认配置构造客户端。
    pub fn new() -> Self {
        Self {
            inner: http_client_builder()
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
        }
    }

    /// 用已有 `reqwest::Client` 构造。
    ///
    /// 仅在启用 feature `reqwest` 时可用。调用方需要自行依赖与当前 SDK 兼容的
    /// `reqwest`，并在该客户端上配置代理、超时和连接池。默认请使用
    /// [`build_http_client`] 与 [`HttpClientOptions`]。
    #[cfg(feature = "reqwest")]
    pub fn from_reqwest(client: reqwest::Client) -> Self {
        Self::from_inner(client)
    }

    /// 返回内部 `reqwest::Client`。
    ///
    /// 仅供本 SDK 产品 crate 发送请求，不属于稳定公开 API。
    #[doc(hidden)]
    pub fn as_reqwest(&self) -> &reqwest::Client {
        &self.inner
    }

    pub(crate) fn inner(&self) -> &reqwest::Client {
        &self.inner
    }

    fn from_inner(client: reqwest::Client) -> Self {
        Self { inner: client }
    }
}

#[cfg(feature = "reqwest")]
impl From<reqwest::Client> for HttpClient {
    fn from(client: reqwest::Client) -> Self {
        Self::from_inner(client)
    }
}

/// 构建 [`HttpClient`] 时使用的传输选项。
///
/// 未设置的字段保持底层 HTTP 客户端默认值。JSON [`crate::SdkClient`] 与 COS 客户端
/// 通过这份选项共用同一套客户端构建逻辑，同时各自保留现有默认超时与重定向策略。
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct HttpClientOptions {
    /// 建立连接（含 TLS）的超时。`None` 表示不额外限制。
    pub connect_timeout: Option<Duration>,
    /// 两次成功读取之间的超时。`None` 表示不额外限制。
    pub read_timeout: Option<Duration>,
    /// 整次请求超时。`None` 表示不额外限制。
    pub timeout: Option<Duration>,
    /// 代理 URL。`None` 表示不设置代理。
    pub proxy: Option<String>,
    /// `User-Agent`。`None` 表示使用底层 HTTP 客户端默认值。
    pub user_agent: Option<String>,
    /// 为 `true` 时禁用自动跟随重定向。
    pub redirect_none: bool,
}

/// 按 [`HttpClientOptions`] 构建 [`HttpClient`]。
///
/// 所有字段都未设置时，行为与默认客户端相同。每次调用都会新建客户端，连接池彼此独立。
/// 需要进程内复用时使用 [`shared_http_client`]。
pub fn build_http_client(options: &HttpClientOptions) -> Result<HttpClient, crate::TransportError> {
    let mut builder = http_client_builder();
    if let Some(timeout) = options.connect_timeout {
        builder = builder.connect_timeout(timeout);
    }
    if let Some(timeout) = options.read_timeout {
        builder = builder.read_timeout(timeout);
    }
    if let Some(timeout) = options.timeout {
        builder = builder.timeout(timeout);
    }
    if let Some(proxy_url) = options.proxy.as_deref() {
        builder =
            builder.proxy(reqwest::Proxy::all(proxy_url).map_err(crate::TransportError::from)?);
    }
    if let Some(user_agent) = options.user_agent.as_deref() {
        builder = builder.user_agent(user_agent);
    }
    if options.redirect_none {
        builder = builder.redirect(reqwest::redirect::Policy::none());
    }
    builder
        .build()
        .map(HttpClient::from_inner)
        .map_err(crate::TransportError::from)
}

/// 按当前 crate 启用的 TLS feature 构造 `reqwest` builder。
pub(crate) fn http_client_builder() -> reqwest::ClientBuilder {
    let builder = reqwest::Client::builder();
    apply_tls_backend(builder)
}

fn apply_tls_backend(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    #[cfg(feature = "native-tls")]
    let builder = builder.tls_backend_native();
    #[cfg(feature = "rustls")]
    let builder = builder.tls_backend_rustls();
    builder
}

/// 按 [`HttpClientOptions`] 返回进程内共享的 [`HttpClient`]。
///
/// 相同选项会复用同一连接池、DNS 缓存和 TLS 会话。JSON 产品客户端与 COS
/// 客户端的默认选项不同，因此会各自持有一份共享客户端。需要完全自定义连接池时，
/// 继续向产品 builder 注入同一个 [`HttpClient`]。
pub fn shared_http_client(
    options: &HttpClientOptions,
) -> Result<HttpClient, crate::TransportError> {
    let mut cache = http_client_cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(entry) = cache.get(options) {
        return Ok(HttpClient::from_inner(entry.client.clone()));
    }
    let client = build_http_client(options)?;
    cache.insert(
        options.clone(),
        CachedHttpClient {
            client: client.inner.clone(),
            #[cfg(test)]
            id: next_cache_id(),
        },
    );
    Ok(client)
}

struct CachedHttpClient {
    client: reqwest::Client,
    #[cfg(test)]
    id: u64,
}

fn http_client_cache() -> &'static Mutex<HashMap<HttpClientOptions, CachedHttpClient>> {
    static CACHE: OnceLock<Mutex<HashMap<HttpClientOptions, CachedHttpClient>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(test)]
fn next_cache_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
pub(crate) fn cached_http_client_id(options: &HttpClientOptions) -> Option<u64> {
    http_client_cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(options)
        .map(|entry| entry.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_options_build() {
        build_http_client(&HttpClientOptions::default()).expect("default client");
    }

    #[test]
    fn proxy_and_timeouts_build() {
        build_http_client(&HttpClientOptions {
            connect_timeout: Some(Duration::from_secs(10)),
            read_timeout: Some(Duration::from_secs(100)),
            timeout: Some(Duration::from_secs(60)),
            proxy: Some("http://127.0.0.1:8080".into()),
            user_agent: Some("tencent-cloud-sdk-test".into()),
            redirect_none: true,
        })
        .expect("client with timeouts, proxy and user-agent");
    }

    #[test]
    fn invalid_proxy_is_rejected() {
        let err = build_http_client(&HttpClientOptions {
            proxy: Some("not a url".into()),
            ..HttpClientOptions::default()
        })
        .unwrap_err();
        assert!(
            err.is_builder(),
            "invalid proxy should fail client build: {err}"
        );
    }

    #[test]
    fn shared_http_client_reuses_same_options() {
        let options = HttpClientOptions {
            user_agent: Some("tencent-cloud-sdk-shared-reuse".into()),
            ..HttpClientOptions::default()
        };
        shared_http_client(&options).expect("first shared client");
        let first = cached_http_client_id(&options).expect("cached after first build");
        shared_http_client(&options).expect("second shared client");
        let second = cached_http_client_id(&options).expect("cached after second build");
        assert_eq!(first, second);
    }

    #[test]
    fn shared_http_client_separates_different_options() {
        let json = HttpClientOptions {
            user_agent: Some("tencent-cloud-sdk-shared-json".into()),
            ..HttpClientOptions::default()
        };
        let cos = HttpClientOptions {
            user_agent: Some("tencent-cloud-sdk-shared-cos".into()),
            redirect_none: true,
            ..HttpClientOptions::default()
        };
        shared_http_client(&json).expect("json shared client");
        shared_http_client(&cos).expect("cos shared client");
        assert_ne!(
            cached_http_client_id(&json).expect("json cached"),
            cached_http_client_id(&cos).expect("cos cached")
        );
    }

    #[test]
    fn shared_http_client_does_not_cache_invalid_proxy() {
        let options = HttpClientOptions {
            proxy: Some("not a url".into()),
            user_agent: Some("tencent-cloud-sdk-shared-bad-proxy".into()),
            ..HttpClientOptions::default()
        };
        let err = shared_http_client(&options).unwrap_err();
        assert!(err.is_builder(), "invalid proxy should fail: {err}");
        assert!(cached_http_client_id(&options).is_none());
    }

    #[test]
    fn hidden_reqwest_accessor_roundtrip() {
        let client = HttpClient::new();
        let _ = client.as_reqwest();
        let _ = client.inner();
    }
}
