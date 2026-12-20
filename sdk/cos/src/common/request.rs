use std::{collections::BTreeMap, time::Duration};

use bon::Builder;
use bytes::Bytes;
use http::{HeaderMap, Method, header::AUTHORIZATION};
use tencent_cloud_common::Credential;
use url::Url;

use crate::{AuthTime, CosError, CosResult, helper::url_decode, new_authorization};

#[derive(Debug, Builder)]
pub(crate) struct CosRequest {
    pub(crate) method: Method,

    pub(crate) url: Url,

    pub(crate) headers: Option<HeaderMap>,

    #[builder(default)]
    pub(crate) query: BTreeMap<String, String>,

    /// 内存请求体（可重试：克隆仅增加引用计数）
    pub(crate) body: Option<Bytes>,

    /// 流式请求体（与 [`body`](Self::body) 二选一）。
    ///
    /// `reqwest::Body` 无法克隆、不可重放，因此设置后请求**只能发送一次、不可重试**，
    /// 需通过 [`into_signed_request`](Self::into_signed_request) 消费式发送。
    pub(crate) stream: Option<reqwest::Body>,

    /// 为 `true` 时，即使 HTTP 方法非幂等也按幂等策略重试 5xx 与网络错误。
    ///
    /// 用于 APPEND Object：接口走 POST，但带 `position` 的追加在冲突时可恢复。
    #[builder(default)]
    pub(crate) retry_server_errors: bool,
}

impl CosRequest {
    /// 生成带签名的 `reqwest::Request`
    ///
    /// 不修改 `self`，每次调用都以当前时间重新签名，因此可在重试循环中反复调用，
    /// 避免长时间重试后签名过期。
    pub(crate) fn to_signed_request(
        &self,
        credential: &Credential,
        expire: Duration,
    ) -> CosResult<reqwest::Request> {
        let authorization = self.authorization(credential, expire)?;

        let mut request = reqwest::Request::try_from(self)?;
        let headers = request.headers_mut();
        headers.insert(AUTHORIZATION, authorization.parse()?);
        if let Some(token) = credential.token().filter(|t| !t.is_empty()) {
            headers.insert("x-cos-security-token", token.parse()?);
        }

        Ok(request)
    }

    /// 组装带签名的一次性 `reqwest::Request`，消费 `self`。
    ///
    /// 用于携带流式 body 的请求：`stream` 优先于 `body`。由于流式 body 无法克隆重放，
    /// 该方法消费 `self` 且**不支持重试**（签名也只计算一次）。
    pub(crate) fn into_signed_request(
        self,
        credential: &Credential,
        expire: Duration,
    ) -> CosResult<reqwest::Request> {
        // 签名只用 method/url/headers/query，与 body 无关；先算好再 move 各字段。
        let authorization = self.authorization(credential, expire)?;

        let mut url = self.url;
        apply_query_pairs(&mut url, &self.query);

        let mut request = reqwest::Request::new(self.method, url);
        if let Some(headers) = self.headers {
            *request.headers_mut() = headers;
        }
        if let Some(stream) = self.stream {
            *request.body_mut() = Some(stream);
        } else if let Some(body) = self.body {
            *request.body_mut() = Some(body.into());
        }

        let headers = request.headers_mut();
        headers.insert(AUTHORIZATION, authorization.parse()?);
        if let Some(token) = credential.token().filter(|t| !t.is_empty()) {
            headers.insert("x-cos-security-token", token.parse()?);
        }

        Ok(request)
    }

    /// 基于原始 headers 与 query 计算 Authorization
    fn authorization(&self, credential: &Credential, expire: Duration) -> CosResult<String> {
        let uri_path = sign_uri_path(&self.url)?;

        let mut sign_headers = BTreeMap::new();
        if let Some(host) = self.url.host_str() {
            let host = match self.url.port() {
                Some(port) => format!("{host}:{port}"),
                None => host.to_string(),
            };
            sign_headers.insert("host".to_string(), host);
        }
        for (key, value) in self.headers.iter().flatten() {
            let name = key.as_str().to_lowercase();
            match std::str::from_utf8(value.as_bytes()) {
                Ok(v) => {
                    sign_headers.insert(name, v.to_string());
                }
                Err(_) if super::sign::is_sign_header(&name) => {
                    return Err(CosError::InvalidParameter(format!(
                        "header `{name}` is not valid UTF-8 and cannot be signed"
                    )));
                }
                Err(_) => {}
            }
        }

        let mut sign_params: BTreeMap<String, String> = self
            .url
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        sign_params.extend(self.query.iter().map(|(k, v)| (k.clone(), v.clone())));

        Ok(new_authorization(
            credential,
            self.method.as_str(),
            &uri_path,
            &sign_headers,
            &sign_params,
            &AuthTime::new(expire),
        ))
    }
}

/// 将查询参数写入 URL。
///
/// 空值参数按 COS 惯例序列化为仅 key（`?referer`），而非 `?referer=`，
/// 避免个别子资源接口路由异常。
fn apply_query_pairs(url: &mut Url, query: &BTreeMap<String, String>) {
    if query.is_empty() {
        return;
    }
    let mut pairs = url.query_pairs_mut();
    for (k, v) in query {
        if v.is_empty() {
            pairs.append_key_only(k);
        } else {
            pairs.append_pair(k, v);
        }
    }
}

/// 计算签名用的 URI 路径
///
/// 官方签名要求 [`UriPathname`] 使用解码后的原始路径，例如 `/测试.jpg`，
/// 请求行里的路径才做 URL 编码。`Url::path()` 返回已编码路径，需先解码还原。
///
/// [`UriPathname`]: https://cloud.tencent.com/document/product/436/7778
fn sign_uri_path(url: &Url) -> CosResult<String> {
    Ok(url_decode(url.path())?)
}

impl TryFrom<&CosRequest> for reqwest::Request {
    type Error = CosError;

    /// `Url`、`HeaderMap` 为浅层克隆，`Bytes` 克隆仅增加引用计数，开销很小。
    ///
    /// 流式 `stream` 无法从 `&CosRequest` 克隆，遇到时直接报错，避免静默发出空 body。
    /// 带 stream 的请求必须走 [`CosRequest::into_signed_request`]。
    fn try_from(req: &CosRequest) -> Result<Self, Self::Error> {
        if req.stream.is_some() {
            return Err(CosError::InvalidParameter(
                "streaming body cannot be cloned; send with into_signed_request".into(),
            ));
        }

        let mut url = req.url.clone();
        apply_query_pairs(&mut url, &req.query);

        let mut request = reqwest::Request::new(req.method.clone(), url);
        if let Some(headers) = &req.headers {
            *request.headers_mut() = headers.clone();
        }
        if let Some(body) = &req.body {
            *request.body_mut() = Some(body.clone().into());
        }

        Ok(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_query_pairs_key_only_for_empty_value() {
        let mut url = Url::parse("https://example.cos.ap-guangzhou.myqcloud.com/").unwrap();
        let query = BTreeMap::from([
            ("referer".into(), String::new()),
            ("id".into(), "abc".into()),
        ]);
        apply_query_pairs(&mut url, &query);
        let q = url.query().unwrap_or_default();
        assert!(q.contains("referer"), "{q}");
        assert!(!q.contains("referer="), "{q}");
        assert!(q.contains("id=abc"), "{q}");
    }

    const BASE: &str = "https://examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com";

    /// (对象键, 期望的签名路径)。签名使用解码后的原始路径，不做 URL 编码。
    const CASES: &[(&str, &str)] = &[
        ("a.txt", "/a.txt"),
        ("dir/sub/a-b_c.d~", "/dir/sub/a-b_c.d~"),
        ("中文 a.txt", "/中文 a.txt"),
        ("iss13/腾讯 云.txt", "/iss13/腾讯 云.txt"),
        ("a+b.txt", "/a+b.txt"),
        ("a(1)!.txt", "/a(1)!.txt"),
        ("a%b.txt", "/a%b.txt"),
    ];

    /// URL 已按 COS 规则编码（`make_bucket_url` 的产出）时，签名路径应还原为原始对象键
    #[test]
    fn test_sign_uri_path_with_encoded_url() {
        for (key, expected) in CASES {
            let url =
                Url::parse(&format!("{BASE}/{}", crate::helper::url_encode_path(key))).unwrap();
            assert_eq!(sign_uri_path(&url).unwrap(), *expected, "key = {key:?}");
        }
    }

    /// URL 未预先编码（由 `url` crate 按自身规则编码）时，签名路径仍应还原为原始对象键
    #[test]
    fn test_sign_uri_path_with_raw_url() {
        for (key, expected) in CASES.iter().filter(|(k, _)| !k.contains('%')) {
            let url = Url::parse(&format!("{BASE}/{key}")).unwrap();
            assert_eq!(sign_uri_path(&url).unwrap(), *expected, "key = {key:?}");
        }
    }

    /// 解码结果不是合法 UTF-8 时返回 `CosError::UrlDecode`
    #[test]
    fn test_sign_uri_path_invalid_utf8() {
        let url = Url::parse(&format!("{BASE}/%FF")).unwrap();
        assert!(matches!(sign_uri_path(&url), Err(CosError::UrlDecode(_))));
    }

    #[test]
    fn test_sign_rejects_non_utf8_signed_header() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "content-type",
            http::HeaderValue::from_bytes(&[0xff, 0xfe]).unwrap(),
        );
        let req = CosRequest::builder()
            .url(Url::parse(BASE).unwrap())
            .method(Method::PUT)
            .headers(headers)
            .build();
        let err = req
            .to_signed_request(
                &tencent_cloud_common::Credential::new("id", "key"),
                Duration::from_secs(60),
            )
            .unwrap_err();
        match err {
            CosError::InvalidParameter(msg) => {
                assert!(msg.contains("content-type"), "{msg}");
            }
            other => panic!("expected InvalidParameter, got {other:?}"),
        }
    }

    #[test]
    fn test_sign_accepts_utf8_meta_header() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-cos-meta-name",
            http::HeaderValue::from_bytes("中文".as_bytes()).unwrap(),
        );
        let req = CosRequest::builder()
            .url(Url::parse(BASE).unwrap())
            .method(Method::PUT)
            .headers(headers)
            .build();
        req.to_signed_request(
            &tencent_cloud_common::Credential::new("id", "key"),
            Duration::from_secs(60),
        )
        .unwrap();
    }

    #[test]
    fn try_from_copies_memory_body() {
        let req = CosRequest::builder()
            .url(Url::parse(BASE).unwrap())
            .method(Method::PUT)
            .body(Bytes::from_static(b"hello"))
            .build();
        let request = reqwest::Request::try_from(&req).unwrap();
        assert_eq!(
            request.body().and_then(|b| b.as_bytes()),
            Some(&b"hello"[..])
        );
    }

    #[test]
    fn try_from_rejects_streaming_body() {
        let req = CosRequest::builder()
            .url(Url::parse(BASE).unwrap())
            .method(Method::PUT)
            .stream(reqwest::Body::from("hello"))
            .build();
        let err = reqwest::Request::try_from(&req).unwrap_err();
        match err {
            CosError::InvalidParameter(msg) => {
                assert!(msg.contains("streaming body"), "{msg}");
            }
            other => panic!("expected InvalidParameter, got {other:?}"),
        }

        let err = req
            .to_signed_request(
                &tencent_cloud_common::Credential::new("id", "key"),
                Duration::from_secs(60),
            )
            .unwrap_err();
        assert!(matches!(err, CosError::InvalidParameter(_)));
    }

    #[test]
    fn into_signed_request_keeps_streaming_body() {
        let req = CosRequest::builder()
            .url(Url::parse(BASE).unwrap())
            .method(Method::PUT)
            .stream(reqwest::Body::from("hello"))
            .build();
        let request = req
            .into_signed_request(
                &tencent_cloud_common::Credential::new("id", "key"),
                Duration::from_secs(60),
            )
            .unwrap();
        assert!(request.body().is_some());
    }
}
