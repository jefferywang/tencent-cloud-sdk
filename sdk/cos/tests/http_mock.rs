//! COS HTTP mock：覆盖签名发送、协议解析与重试，不访问真实 COS。

use std::{collections::BTreeMap, time::Duration};

use tencent_cloud_common::Credential;
use tencent_cloud_cos::{
    AuthTime, BaseUrl, CosClient, CosError, new_authorization,
    object::{PostObjectOptions, PutFetchTaskOptions},
};
use url::Url;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

const SECRET_ID: &str = "AKIDEXAMPLE";
const SECRET_KEY: &str = "SECRETKEYEXAMPLE";
const BUCKET: &str = "examplebucket-1250000000";

fn credential() -> Credential {
    Credential::new(SECRET_ID, SECRET_KEY)
}

fn mock_client(server: &MockServer) -> CosClient {
    let uri = Url::parse(&server.uri()).expect("mock server uri");
    let base = BaseUrl {
        bucket_url: Some(uri.clone()),
        fetch_url: Some(uri),
        ..Default::default()
    };
    CosClient::builder()
        .credential(credential())
        .base_url(base)
        .enable_crc(false)
        .retry_count(1)
        .retry_interval(Duration::from_millis(1))
        .build()
        .expect("mock client")
}

fn header_map(req: &wiremock::Request) -> BTreeMap<String, String> {
    let mut headers = BTreeMap::new();
    if let Some(host) = req.url.host_str() {
        let host = match req.url.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_string(),
        };
        headers.insert("host".to_string(), host);
    }
    for (name, value) in &req.headers {
        if let Ok(value) = value.to_str() {
            headers.insert(name.as_str().to_ascii_lowercase(), value.to_string());
        }
    }
    headers
}

fn query_map(req: &wiremock::Request) -> BTreeMap<String, String> {
    req.url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

fn authorization_field<'a>(auth: &'a str, name: &str) -> &'a str {
    auth.split('&')
        .find_map(|part| part.strip_prefix(&format!("{name}=")))
        .unwrap_or_else(|| panic!("missing {name} in {auth}"))
}

fn assert_request_signature(req: &wiremock::Request) {
    let auth = req
        .headers
        .get("authorization")
        .expect("Authorization")
        .to_str()
        .expect("Authorization utf-8");
    let sign_time = authorization_field(auth, "q-sign-time");
    let key_time = authorization_field(auth, "q-key-time");
    let (sign_start, sign_end) = sign_time.split_once(';').expect("q-sign-time");
    let (key_start, key_end) = key_time.split_once(';').expect("q-key-time");
    let auth_time = AuthTime::builder()
        .sign_start_time(sign_start.parse().expect("sign start"))
        .sign_end_time(sign_end.parse().expect("sign end"))
        .key_start_time(key_start.parse().expect("key start"))
        .key_end_time(key_end.parse().expect("key end"))
        .build();

    // reqwest 会在发送时补 Content-Length 等头；签名只覆盖 Authorization 里声明的 q-header-list。
    let signed = header_map(req);
    let mut headers = BTreeMap::new();
    for name in authorization_field(auth, "q-header-list")
        .split(';')
        .filter(|name| !name.is_empty())
    {
        let value = signed
            .get(name)
            .unwrap_or_else(|| panic!("signed header `{name}` missing from request"));
        headers.insert(name.to_string(), value.clone());
    }

    let expected = new_authorization(
        &credential(),
        req.method.as_str(),
        req.url.path(),
        &headers,
        &query_map(req),
        &auth_time,
    );
    assert_eq!(
        auth, expected,
        "Authorization must match local COS signature"
    );
}

async fn received(server: &MockServer) -> Vec<wiremock::Request> {
    server.received_requests().await.expect("received requests")
}

#[tokio::test]
async fn put_and_get_round_trip_with_signature() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/hello.txt"))
        .respond_with(ResponseTemplate::new(200).insert_header("ETag", "\"etag-put\""))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/hello.txt"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"hello cos".as_slice()))
        .mount(&server)
        .await;

    let client = mock_client(&server);
    client
        .object()
        .put("hello.txt", b"hello cos".as_slice(), None)
        .await
        .expect("put");
    let body = client
        .object()
        .get("hello.txt", None)
        .await
        .expect("get")
        .bytes()
        .await
        .expect("body");
    assert_eq!(&body[..], b"hello cos");

    let requests = received(&server).await;
    assert_eq!(requests.len(), 2);
    for req in &requests {
        assert_request_signature(req);
    }
}

#[tokio::test]
async fn copy_http_200_xml_error_is_server_error() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/dest.txt"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("Content-Type", "application/xml")
                .set_body_string(
                    "<Error><Code>InternalError</Code><Message>copy failed</Message><RequestId>req-copy</RequestId></Error>",
                ),
        )
        .mount(&server)
        .await;

    let err = mock_client(&server)
        .object()
        .copy(
            "dest.txt",
            "examplebucket-1250000000.cos.ap-guangzhou.myqcloud.com/src.txt",
            None,
        )
        .await
        .expect_err("copy should fail");
    match err {
        CosError::Server(resp) => {
            assert_eq!(resp.status_code, 200);
            assert_eq!(resp.code, "InternalError");
            assert_eq!(resp.message, "copy failed");
            assert_eq!(resp.request_id, "req-copy");
        }
        other => panic!("expected CosError::Server, got {other:?}"),
    }

    let requests = received(&server).await;
    assert_eq!(requests.len(), 1);
    assert_request_signature(&requests[0]);
}

#[tokio::test]
async fn post_object_201_parses_post_response() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/"))
        .respond_with(
            ResponseTemplate::new(201)
                .insert_header("Content-Type", "application/xml")
                .set_body_string(
                    r#"<PostResponse>
  <Location>http://examplebucket-1250000000.cos.ap-beijing.myqcloud.com/exampleobject</Location>
  <Bucket>examplebucket-1250000000</Bucket>
  <Key>exampleobject</Key>
  <ETag>"aa259a62513358f69e98e72e59856d88"</ETag>
</PostResponse>"#,
                ),
        )
        .mount(&server)
        .await;

    let resp = mock_client(&server)
        .object()
        .post(
            "exampleobject",
            b"hello".as_slice(),
            "exampleobject",
            Some(
                PostObjectOptions::builder()
                    .success_action_status("201")
                    .build(),
            ),
        )
        .await
        .expect("post 201");
    assert_eq!(resp.status_code, 201);
    assert_eq!(resp.data.bucket.as_deref(), Some(BUCKET));
    assert_eq!(resp.data.key.as_deref(), Some("exampleobject"));
    assert_eq!(
        resp.data.etag.as_deref(),
        Some("\"aa259a62513358f69e98e72e59856d88\"")
    );
}

#[tokio::test]
async fn fetch_http_200_nonzero_code_is_server_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/examplebucket-1250000000/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 1,
            "message": "failed",
            "request_id": "rid-fetch",
            "data": { "taskid": "" }
        })))
        .mount(&server)
        .await;

    let err = mock_client(&server)
        .object()
        .put_fetch_task(
            PutFetchTaskOptions::builder()
                .url("http://example.com/a.mp4")
                .key("a.mp4")
                .build(),
            Some(BUCKET),
        )
        .await
        .expect_err("fetch should fail");
    match err {
        CosError::Server(resp) => {
            assert_eq!(resp.status_code, 200);
            assert_eq!(resp.code, "1");
            assert_eq!(resp.message, "failed");
            assert_eq!(resp.request_id, "rid-fetch");
        }
        other => panic!("expected CosError::Server, got {other:?}"),
    }
}

#[tokio::test]
async fn get_retries_server_error_then_succeeds() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/retry.txt"))
        .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/retry.txt"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"ok".as_slice()))
        .mount(&server)
        .await;

    let body = mock_client(&server)
        .object()
        .get("retry.txt", None)
        .await
        .expect("get after retry")
        .bytes()
        .await
        .expect("body");
    assert_eq!(&body[..], b"ok");
    assert_eq!(received(&server).await.len(), 2);
}

#[tokio::test]
async fn get_honors_retry_after_on_429() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/limited.txt"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "0")
                .set_body_string("slow down"),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/limited.txt"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"ok".as_slice()))
        .mount(&server)
        .await;

    let started = std::time::Instant::now();
    let body = mock_client(&server)
        .object()
        .get("limited.txt", None)
        .await
        .expect("get after 429")
        .bytes()
        .await
        .expect("body");
    assert_eq!(&body[..], b"ok");
    assert_eq!(received(&server).await.len(), 2);
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[tokio::test]
async fn post_does_not_retry_server_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/"))
        .respond_with(
            ResponseTemplate::new(500)
                .insert_header("Content-Type", "application/xml")
                .set_body_string(
                    "<Error><Code>InternalError</Code><Message>post failed</Message></Error>",
                ),
        )
        .mount(&server)
        .await;

    let err = mock_client(&server)
        .object()
        .post("no-retry.txt", b"hello".as_slice(), "no-retry.txt", None)
        .await
        .expect_err("post 500");
    assert!(matches!(err, CosError::Server(resp) if resp.status_code == 500));
    assert_eq!(received(&server).await.len(), 1);
}

fn mock_client_with_max_elapsed(server: &MockServer, max_elapsed: Duration) -> CosClient {
    let uri = Url::parse(&server.uri()).expect("mock server uri");
    let base = BaseUrl {
        bucket_url: Some(uri.clone()),
        fetch_url: Some(uri),
        ..Default::default()
    };
    CosClient::builder()
        .credential(credential())
        .base_url(base)
        .enable_crc(false)
        .retry_count(3)
        .retry_interval(Duration::from_millis(1))
        .max_elapsed(max_elapsed)
        .build()
        .expect("mock client")
}

#[tokio::test]
async fn max_elapsed_stops_429_retries() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/limited.txt"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "5")
                .set_body_string("slow down"),
        )
        .mount(&server)
        .await;

    let started = std::time::Instant::now();
    let err = mock_client_with_max_elapsed(&server, Duration::from_millis(80))
        .object()
        .get("limited.txt", None)
        .await
        .expect_err("429 after budget");
    assert!(matches!(err, CosError::Server(resp) if resp.status_code == 429));
    assert_eq!(received(&server).await.len(), 1);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "max_elapsed should stop before the 5s Retry-After, elapsed={:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn max_elapsed_does_not_abort_in_flight_upload() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/large.bin"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(200))
                .insert_header("ETag", "\"etag-put\""),
        )
        .mount(&server)
        .await;

    mock_client_with_max_elapsed(&server, Duration::from_millis(50))
        .object()
        .put("large.bin", b"payload".as_slice(), None)
        .await
        .expect("in-flight upload should finish");
    assert_eq!(received(&server).await.len(), 1);
}

#[tokio::test]
async fn max_elapsed_does_not_abort_in_flight_download() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/large.bin"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(200))
                .set_body_bytes(b"payload".as_slice()),
        )
        .mount(&server)
        .await;

    let body = mock_client_with_max_elapsed(&server, Duration::from_millis(50))
        .object()
        .get("large.bin", None)
        .await
        .expect("in-flight download should finish")
        .bytes()
        .await
        .expect("body");
    assert_eq!(&body[..], b"payload");
    assert_eq!(received(&server).await.len(), 1);
}
