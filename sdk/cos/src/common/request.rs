use std::{collections::BTreeMap, time::Duration};

use bon::Builder;
use bytes::Bytes;
use http::{HeaderMap, Method, header::AUTHORIZATION};
use tencent_cloud_common::Credential;
use url::Url;

use crate::{
    AuthTime, CosError, CosResult,
    helper::{url_decode, url_encode_path},
    new_authorization,
};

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
            if let Ok(v) = value.to_str() {
                sign_headers.insert(key.as_str().to_lowercase(), v.to_string());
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
/// `Url::path()` 返回的是已编码路径，且编码规则与 COS 不同（如保留 `(`、`)`、`!`），
/// 需先解码还原对象键，再按 COS 规则编码一次，避免二次编码或编码不一致。
fn sign_uri_path(url: &Url) -> CosResult<String> {
    Ok(url_encode_path(&url_decode(url.path())?))
}

impl TryFrom<&CosRequest> for reqwest::Request {
    type Error = CosError;

    /// `Url`、`HeaderMap` 为浅层克隆，`Bytes` 克隆仅增加引用计数，开销很小
    fn try_from(req: &CosRequest) -> Result<Self, Self::Error> {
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

    /// (对象键, 期望的签名路径)
    const CASES: &[(&str, &str)] = &[
        ("a.txt", "/a.txt"),
        ("dir/sub/a-b_c.d~", "/dir/sub/a-b_c.d~"),
        ("中文 a.txt", "/%E4%B8%AD%E6%96%87%20a.txt"),
        ("a+b.txt", "/a%2Bb.txt"),
        ("a(1)!.txt", "/a%281%29%21.txt"),
        ("a%b.txt", "/a%25b.txt"),
    ];

    /// URL 已按 COS 规则编码（`make_bucket_url` 的产出）时，签名路径不应被二次编码
    #[test]
    fn test_sign_uri_path_with_encoded_url() {
        for (key, expected) in CASES {
            let url = Url::parse(&format!("{BASE}/{}", url_encode_path(key))).unwrap();
            assert_eq!(sign_uri_path(&url).unwrap(), *expected, "key = {key:?}");
        }
    }

    /// URL 未预先编码（由 `url` crate 按自身规则编码）时，签名路径仍应符合 COS 规则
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
}
