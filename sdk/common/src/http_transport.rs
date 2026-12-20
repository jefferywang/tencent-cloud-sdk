use std::time::Duration;

/// 构建 [`reqwest::Client`] 时使用的传输选项。
///
/// 未设置的字段保持 `reqwest` 默认值。JSON [`crate::SdkClient`] 与 COS 客户端
/// 通过这份选项共用同一套客户端构建逻辑，同时各自保留现有默认超时与重定向策略。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HttpClientOptions {
    /// 建立连接（含 TLS）的超时。`None` 表示不额外限制。
    pub connect_timeout: Option<Duration>,
    /// 两次成功读取之间的超时。`None` 表示不额外限制。
    pub read_timeout: Option<Duration>,
    /// 整次请求超时。`None` 表示不额外限制。
    pub timeout: Option<Duration>,
    /// 代理 URL。`None` 表示不设置代理。
    pub proxy: Option<String>,
    /// `User-Agent`。`None` 表示使用 `reqwest` 默认值。
    pub user_agent: Option<String>,
    /// 为 `true` 时禁用自动跟随重定向。
    pub redirect_none: bool,
}

/// 按 [`HttpClientOptions`] 构建 [`reqwest::Client`]。
///
/// 所有字段都未设置时，行为与 [`reqwest::Client::builder`] 再 [`build`](reqwest::ClientBuilder::build)
/// 相同。
pub fn build_http_client(options: &HttpClientOptions) -> Result<reqwest::Client, reqwest::Error> {
    let mut builder = reqwest::Client::builder();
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
        builder = builder.proxy(reqwest::Proxy::all(proxy_url)?);
    }
    if let Some(user_agent) = options.user_agent.as_deref() {
        builder = builder.user_agent(user_agent);
    }
    if options.redirect_none {
        builder = builder.redirect(reqwest::redirect::Policy::none());
    }
    builder.build()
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
}
