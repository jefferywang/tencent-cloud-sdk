//! SSE（`text/event-stream`）流式响应。

use std::{collections::VecDeque, fmt, marker::PhantomData, time::Duration};

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{SdkError, SdkResult, error::request_id_from_headers};

/// 流式响应，逐条返回服务端事件。
///
/// 由 [`SdkClient::execute_stream`](crate::SdkClient::execute_stream) 或产品客户端的流式方法创建。
/// 提前丢弃本对象会断开连接，服务端不再继续返回。
///
/// ```no_run
/// # async fn demo(mut stream: tencent_cloud_common::EventStream<serde_json::Value>)
/// # -> tencent_cloud_common::SdkResult<()> {
/// while let Some(event) = stream.next_event().await? {
///     println!("{event}");
/// }
/// # Ok(())
/// # }
/// ```
pub struct EventStream<T> {
    response: reqwest::Response,
    decoder: SseDecoder,
    idle_timeout: Duration,
    request_id: Option<String>,
    done: bool,
    _event: PhantomData<fn() -> T>,
}

impl<T> fmt::Debug for EventStream<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EventStream")
            .field("request_id", &self.request_id)
            .field("idle_timeout", &self.idle_timeout)
            .field("done", &self.done)
            .finish_non_exhaustive()
    }
}

impl<T> EventStream<T> {
    pub(crate) fn new(response: reqwest::Response, idle_timeout: Duration) -> Self {
        Self {
            request_id: request_id_from_headers(response.headers()),
            response,
            decoder: SseDecoder::default(),
            idle_timeout,
            done: false,
            _event: PhantomData,
        }
    }

    /// 响应头 `X-TC-RequestId` 中的请求 ID。流建立后即可读取。
    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }
}

impl<T: DeserializeOwned> EventStream<T> {
    /// 读取下一条事件。流正常结束时返回 `Ok(None)`。
    ///
    /// 超过 [`HttpProfile::req_timeout`](crate::HttpProfile) 没有收到新数据时返回超时错误。
    /// 返回错误后流即终止，之后的调用都返回 `Ok(None)`。
    ///
    /// 本方法可安全取消：放在 `tokio::select!` 中被打断时，不会丢失已收到的数据。
    pub async fn next_event(&mut self) -> SdkResult<Option<T>> {
        while !self.done {
            if let Some(event) = self.decoder.next() {
                if event.data == b"[DONE]" {
                    self.done = true;
                    break;
                }
                let parsed = self.parse(event);
                self.done = parsed.is_err();
                return parsed.map(Some);
            }
            if self.decoder.finished {
                self.done = true;
                break;
            }

            match tokio::time::timeout(self.idle_timeout, self.response.chunk()).await {
                Ok(Ok(Some(chunk))) => self.decoder.push(&chunk),
                Ok(Ok(None)) => self.decoder.finish(),
                Ok(Err(err)) => {
                    self.done = true;
                    return Err(SdkError::http(err, self.request_id.clone()));
                }
                Err(err) => {
                    self.done = true;
                    return Err(SdkError::elapsed(
                        "timed out waiting for the next stream event",
                        err,
                        self.request_id.clone(),
                    ));
                }
            }
        }
        Ok(None)
    }

    fn parse(&self, event: SseEvent) -> SdkResult<T> {
        let value: Value = match serde_json::from_slice(&event.data) {
            Ok(value) => value,
            // `event: error` 的内容可能不是 JSON，保留原文便于排查。
            Err(_) if event.is_error => return Err(unknown_stream_error(&event.data)),
            Err(err) => return Err(SdkError::json(err, self.request_id.clone())),
        };
        if let Some(err) = self.api_error(&value) {
            return Err(err);
        }
        if event.is_error {
            return Err(unknown_stream_error(&event.data));
        }
        serde_json::from_value(value).map_err(|err| SdkError::json(err, self.request_id.clone()))
    }

    /// 识别事件中的云 API 错误，兼容 `{"Error": {..}}` 与 `{"Response": {"Error": {..}}}`。
    fn api_error(&self, value: &Value) -> Option<SdkError> {
        let body = value.get("Response").unwrap_or(value);
        let error = body.get("Error").filter(|error| error.is_object())?;
        let text = |key: &str| match error.get(key) {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Null) | None => String::new(),
            Some(other) => other.to_string(),
        };
        Some(SdkError::ApiError {
            code: text("Code"),
            message: text("Message"),
            request_id: body
                .get("RequestId")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .or_else(|| self.request_id.clone())
                .unwrap_or_default(),
        })
    }
}

fn unknown_stream_error(data: &[u8]) -> SdkError {
    SdkError::Unknown(format!(
        "stream returned an error event: {}",
        String::from_utf8_lossy(data)
    ))
}

#[derive(Debug, Default, PartialEq, Eq)]
struct SseEvent {
    data: Vec<u8>,
    is_error: bool,
}

/// 增量 SSE 解析器。
///
/// 按字节缓存未完成的行，因此数据块可以在任意位置断开，包括多字节字符中间。
/// 行尾支持 `\n` 与 `\r\n`。
#[derive(Debug, Default)]
struct SseDecoder {
    line: Vec<u8>,
    data: Option<Vec<u8>>,
    is_error: bool,
    ready: VecDeque<SseEvent>,
    finished: bool,
}

impl SseDecoder {
    fn next(&mut self) -> Option<SseEvent> {
        self.ready.pop_front()
    }

    fn push(&mut self, chunk: &[u8]) {
        for part in chunk.split_inclusive(|byte| *byte == b'\n') {
            self.line.extend_from_slice(part);
            if part.ends_with(b"\n") {
                self.end_line();
            }
        }
    }

    /// 响应体结束。最后一条事件缺少空行时也要交付。
    fn finish(&mut self) {
        if !self.line.is_empty() {
            self.end_line();
        }
        self.dispatch();
        self.finished = true;
    }

    fn end_line(&mut self) {
        let mut line = std::mem::take(&mut self.line);
        if line.ends_with(b"\n") {
            line.pop();
        }
        if line.ends_with(b"\r") {
            line.pop();
        }
        if line.is_empty() {
            self.dispatch();
            return;
        }

        let (field, value) = match line.iter().position(|byte| *byte == b':') {
            Some(index) => {
                let value = &line[index + 1..];
                (&line[..index], value.strip_prefix(b" ").unwrap_or(value))
            }
            None => (line.as_slice(), &b""[..]),
        };
        match field {
            b"data" => match &mut self.data {
                Some(data) => {
                    data.push(b'\n');
                    data.extend_from_slice(value);
                }
                None => self.data = Some(value.to_vec()),
            },
            b"event" => self.is_error = value == b"error",
            // 注释行（字段名为空）、`id`、`retry` 不影响业务数据。
            _ => {}
        }
    }

    fn dispatch(&mut self) {
        let is_error = std::mem::take(&mut self.is_error);
        if let Some(data) = self.data.take().filter(|data| !data.is_empty()) {
            self.ready.push_back(SseEvent { data, is_error });
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{header, method},
    };

    use super::*;
    use crate::{
        ClientProfile, Credential, HttpProfile, Schema, SdkClient, SdkRequest, constant_backoff,
    };

    #[derive(Debug, Deserialize, PartialEq)]
    #[serde(rename_all = "PascalCase")]
    struct Chunk {
        text: String,
    }

    fn client(endpoint: &str, timeout: Duration, profile: ClientProfile) -> SdkClient {
        SdkClient::builder()
            .credential(Credential::new("AKIDtest", "test"))
            .http_profile(
                HttpProfile::builder()
                    .schema(Schema::Http)
                    .req_timeout(timeout)
                    .build(),
            )
            .client_profile(profile)
            .endpoint(endpoint)
            .client_name("SDK_RUST_TEST")
            .build()
            .expect("client")
    }

    fn request() -> SdkRequest<()> {
        SdkRequest::builder()
            .service("cls")
            .action("ChatCompletions")
            .version("2020-10-16")
            .build()
    }

    async fn open(endpoint: &str, timeout: Duration) -> SdkResult<EventStream<Chunk>> {
        client(endpoint, timeout, ClientProfile::default())
            .execute_stream(request())
            .await
    }

    /// 启动只处理一次请求的服务，按给定间隔逐块写出响应体。
    async fn serve_chunks(parts: Vec<Vec<u8>>, interval: Duration, ending: Ending) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut received = Vec::new();
            let mut buf = [0u8; 4096];
            // 测试请求体固定为 `{}`。
            while !received.ends_with(b"\r\n\r\n{}") {
                let read = socket.read(&mut buf).await.unwrap();
                assert!(read > 0, "client closed before sending the request");
                received.extend_from_slice(&buf[..read]);
            }
            socket
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\n\
                      X-TC-RequestId: req-1\r\nTransfer-Encoding: chunked\r\n\r\n",
                )
                .await
                .unwrap();
            for part in parts {
                let head = format!("{:x}\r\n", part.len());
                let _ = socket.write_all(head.as_bytes()).await;
                let _ = socket.write_all(&part).await;
                let _ = socket.write_all(b"\r\n").await;
                tokio::time::sleep(interval).await;
            }
            match ending {
                Ending::Complete => {
                    let _ = socket.write_all(b"0\r\n\r\n").await;
                }
                Ending::Truncated => {}
                Ending::Stall => std::future::pending::<()>().await,
            }
        });
        addr
    }

    enum Ending {
        Complete,
        Truncated,
        Stall,
    }

    fn decode(parts: &[&[u8]]) -> Vec<Vec<u8>> {
        let mut decoder = SseDecoder::default();
        for part in parts {
            decoder.push(part);
        }
        decoder.finish();
        std::iter::from_fn(|| decoder.next())
            .map(|event| event.data)
            .collect()
    }

    #[test]
    fn decoder_accepts_any_chunk_boundary() {
        let input = "id: 1\r\ndata: {\"a\":\"日志\"}\r\n\r\n: ping\n\nid: 2\ndata:x\ndata: y\n\n";
        let expected = vec!["{\"a\":\"日志\"}".as_bytes().to_vec(), b"x\ny".to_vec()];
        assert_eq!(decode(&[input.as_bytes()]), expected);
        for split in 0..input.len() {
            let (head, tail) = input.as_bytes().split_at(split);
            assert_eq!(decode(&[head, tail]), expected, "split at {split}");
        }
        let bytes: Vec<&[u8]> = input.as_bytes().chunks(1).collect();
        assert_eq!(decode(&bytes), expected);
    }

    #[test]
    fn decoder_delivers_last_event_without_blank_line() {
        assert_eq!(decode(&[b"data: 1\n\ndata: 2"]), [b"1", b"2"]);
    }

    #[tokio::test]
    async fn stream_may_outlive_req_timeout_while_data_keeps_coming() {
        let body = "data: {\"Text\":\"日志\"}\n\ndata: {\"Text\":\"服务\"}\n\n".as_bytes();
        // 在“日”的三个字节中间断开。
        let parts = vec![
            body[..16].to_vec(),
            body[16..30].to_vec(),
            body[30..].to_vec(),
            b": keep-alive\n\n".to_vec(),
        ];
        let timeout = Duration::from_millis(1000);
        let addr = serve_chunks(parts, Duration::from_millis(400), Ending::Complete).await;

        let started = std::time::Instant::now();
        let mut stream = open(&addr, timeout).await.unwrap();
        assert_eq!(stream.request_id(), Some("req-1"));
        assert_eq!(stream.next_event().await.unwrap().unwrap().text, "日志");
        assert_eq!(stream.next_event().await.unwrap().unwrap().text, "服务");
        assert_eq!(stream.next_event().await.unwrap(), None);
        assert_eq!(stream.next_event().await.unwrap(), None);
        assert!(started.elapsed() > timeout);
    }

    #[tokio::test]
    async fn idle_stream_times_out_and_terminates() {
        let parts = vec![b"data: {\"Text\":\"a\"}\n\n".to_vec()];
        let addr = serve_chunks(parts, Duration::ZERO, Ending::Stall).await;
        let mut stream = open(&addr, Duration::from_millis(300)).await.unwrap();
        assert_eq!(stream.next_event().await.unwrap().unwrap().text, "a");
        match stream.next_event().await.unwrap_err() {
            SdkError::HttpError { source, request_id } => {
                assert!(source.is_timeout());
                assert_eq!(request_id.as_deref(), Some("req-1"));
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert_eq!(stream.next_event().await.unwrap(), None);
    }

    #[tokio::test]
    async fn truncated_connection_is_an_error() {
        let parts = vec![b"data: {\"Text\":\"a\"}\n\n".to_vec()];
        let addr = serve_chunks(parts, Duration::ZERO, Ending::Truncated).await;
        let mut stream = open(&addr, Duration::from_secs(5)).await.unwrap();
        assert_eq!(stream.next_event().await.unwrap().unwrap().text, "a");
        assert!(matches!(
            stream.next_event().await,
            Err(SdkError::HttpError { .. })
        ));
    }

    #[tokio::test]
    async fn waiting_for_headers_times_out() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let err = open(&addr, Duration::from_millis(200)).await.unwrap_err();
        assert!(matches!(err, SdkError::HttpError { source, .. } if source.is_timeout()));
    }

    fn sse(body: &str) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_raw(body.as_bytes().to_vec(), "text/event-stream")
    }

    #[tokio::test]
    async fn done_marker_ends_stream() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(sse(
                "data: {\"Text\":\"a\"}\n\ndata: [DONE]\n\ndata: {\"Text\":\"b\"}\n\n",
            ))
            .mount(&server)
            .await;
        let mut stream = open(&server.uri(), Duration::from_secs(5)).await.unwrap();
        assert_eq!(stream.next_event().await.unwrap().unwrap().text, "a");
        assert_eq!(stream.next_event().await.unwrap(), None);
    }

    #[tokio::test]
    async fn errors_inside_stream_are_reported() {
        for body in [
            r#"{"Error":{"Code":"InternalError","Message":"boom"},"RequestId":"r-9"}"#,
            r#"{"Response":{"Error":{"Code":"InternalError","Message":"boom"},"RequestId":"r-9"}}"#,
        ] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .respond_with(sse(&format!("data: {body}\n\n")))
                .mount(&server)
                .await;
            let mut stream = open(&server.uri(), Duration::from_secs(5)).await.unwrap();
            match stream.next_event().await.unwrap_err() {
                SdkError::ApiError {
                    code, request_id, ..
                } => {
                    assert_eq!(code, "InternalError");
                    assert_eq!(request_id, "r-9");
                }
                other => panic!("unexpected error: {other:?}"),
            }
        }

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(sse("event: error\ndata: overloaded\n\n"))
            .mount(&server)
            .await;
        let mut stream = open(&server.uri(), Duration::from_secs(5)).await.unwrap();
        let err = stream.next_event().await.unwrap_err();
        assert!(err.to_string().contains("overloaded"));
    }

    fn json_error(code: &str) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "Response": {
                "RequestId": "r-1",
                "Error": { "Code": code, "Message": "failed" }
            }
        }))
    }

    #[tokio::test]
    async fn json_error_response_becomes_api_error() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(json_error("AuthFailure.SignatureFailure"))
            .expect(1)
            .mount(&server)
            .await;
        let err = open(&server.uri(), Duration::from_secs(5))
            .await
            .unwrap_err();
        assert!(matches!(
            &err,
            SdkError::ApiError { code, .. } if code == "AuthFailure.SignatureFailure"
        ));
        assert_eq!(err.request_id(), Some("r-1"));
    }

    #[tokio::test]
    async fn rate_limit_is_retried_before_stream_starts() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(json_error("RequestLimitExceeded"))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .respond_with(sse("data: {\"Text\":\"ok\"}\n\n"))
            .mount(&server)
            .await;
        let profile = ClientProfile::builder()
            .rate_limit_exceeded_max_retries(1)
            .rate_limit_exceeded_retry_duration(constant_backoff(Duration::from_millis(1)))
            .build();
        let mut stream: EventStream<Chunk> = client(&server.uri(), Duration::from_secs(5), profile)
            .execute_stream(request())
            .await
            .unwrap();
        assert_eq!(stream.next_event().await.unwrap().unwrap().text, "ok");
    }

    #[tokio::test]
    async fn request_endpoint_overrides_client_endpoint_and_signed_host() {
        let server = MockServer::start().await;
        let host = server.address().to_string();
        Mock::given(method("POST"))
            .and(header("host", host.as_str()))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": { "RequestId": "r-1", "Text": "ok" }
            })))
            .expect(1)
            .mount(&server)
            .await;
        // 客户端域名不可达；开启熔断也不能影响请求自带的域名。
        let profile = ClientProfile::builder()
            .disable_region_breaker(false)
            .build();
        let request: SdkRequest<()> = SdkRequest::builder()
            .endpoint(server.uri())
            .service("cls")
            .action("ChatCompletions")
            .version("2020-10-16")
            .build();
        let resp = client("127.0.0.1:1", Duration::from_secs(5), profile)
            .execute::<_, Chunk>(request)
            .await
            .unwrap();
        assert_eq!(resp.text, "ok");
    }
}
