//! AI 对话相关接口。

use tencent_cloud_common::{EventStream, SdkError, SdkRequest, SdkResponse, SdkResult};

use crate::{API_VERSION, Client, SERVICE_NAME};

impl Client {
    /// 发起一次对话请求，支持智能生成检索分析语句等 AI 功能（ChatCompletions，非流式）。
    ///
    /// 一次返回完整结果，内容在 [`crate::Choice::message`]。非流式调用耗时较长，`text2insight`
    /// 可能超过默认的 60 秒超时，请按需调大 [`HttpProfile`](crate::HttpProfile) 的 `req_timeout`，
    /// 或改用 [`Client::chat_completions_stream`]。
    ///
    /// 请求发往 AI 接口专用域名，见 [`crate::AI_ENDPOINT`]。
    /// 请求中 `stream` 为 `true` 时返回 [`SdkError::InvalidParameter`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/130043>
    pub async fn chat_completions(
        &self,
        request: crate::ChatCompletionsRequest,
    ) -> SdkResult<SdkResponse<crate::ChatCompletionsResponse>> {
        if request.stream == Some(true) {
            return Err(SdkError::InvalidParameter {
                field: "Stream".into(),
                message: "use chat_completions_stream for streaming calls".into(),
            });
        }
        self.execute(self.chat_request(request)).await
    }

    /// 发起一次流式对话请求（ChatCompletions，SSE）。
    ///
    /// SDK 自动把请求的 `stream` 设为 `true`。用 [`EventStream::next_event`] 逐段读取，
    /// 拼接各段 [`crate::Choice::delta`] 的内容得到完整结果。
    ///
    /// - 正常结束时，最后一段的 [`crate::Choice::finish_reason`] 为 `stop`，并带有 Token 用量
    /// - `finish_reason` 为 `sensitive` 表示安全审核未通过，已展示的内容需要由调用方撤回
    /// - `req_timeout` 限制的是等待响应和相邻两段数据的间隔，不限制总时长
    /// - 开始返回数据后出错不会自动重试
    ///
    /// 请求发往 AI 接口专用域名，见 [`crate::AI_ENDPOINT`]。
    ///
    /// 官方文档：<https://cloud.tencent.com/document/product/614/130043>
    pub async fn chat_completions_stream(
        &self,
        mut request: crate::ChatCompletionsRequest,
    ) -> SdkResult<EventStream<crate::ChatCompletionsResponse>> {
        request.stream = Some(true);
        self.execute_stream(self.chat_request(request)).await
    }

    fn chat_request(
        &self,
        request: crate::ChatCompletionsRequest,
    ) -> SdkRequest<crate::ChatCompletionsRequest> {
        SdkRequest::builder()
            .endpoint(self.ai_endpoint.as_str())
            .service(SERVICE_NAME)
            .action("ChatCompletions")
            .version(API_VERSION)
            .payload(request)
            .build()
    }
}

#[cfg(test)]
mod tests {
    use tencent_cloud_common::Schema;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_partial_json, header, method},
    };

    use super::*;
    use crate::{
        AI_INTERNAL_ENDPOINT, ChatCompletionsRequest, Credential, HttpProfile, Message, Region,
    };

    fn request() -> ChatCompletionsRequest {
        ChatCompletionsRequest::builder()
            .model("text2sql")
            .messages(vec![
                Message::builder()
                    .role("user")
                    .content("再统计5xx的")
                    .build(),
            ])
            .build()
    }

    /// 普通接口域名不可达，只有 AI 域名指向 mock 服务。
    fn mock_client(server: &MockServer) -> Client {
        Client::builder()
            .credential(Credential::new("AKIDtest", "test"))
            .region(Region::Guangzhou)
            .endpoint("127.0.0.1:1")
            .ai_endpoint(server.uri())
            .http_profile(HttpProfile::builder().schema(Schema::Http).build())
            .build()
            .unwrap()
    }

    #[test]
    fn ai_requests_use_dedicated_endpoint() {
        let credential = Credential::new("AKIDtest", "test");
        let client = Client::new_with_region(credential.clone(), Region::Guangzhou).unwrap();
        assert_eq!(
            client.chat_request(request()).endpoint().as_deref(),
            Some("cls.ai.tencentcloudapi.com")
        );

        let internal = Client::builder()
            .credential(credential.clone())
            .region(Region::Guangzhou)
            .ai_endpoint(AI_INTERNAL_ENDPOINT)
            .build()
            .unwrap();
        assert_eq!(
            internal.chat_request(request()).endpoint().as_deref(),
            Some("cls.ai.internal.tencentcloudapi.com")
        );

        let invalid = Client::builder()
            .credential(credential)
            .region(Region::Guangzhou)
            .ai_endpoint("bad host")
            .build();
        assert!(matches!(invalid, Err(SdkError::InvalidEndpoint(_))));
    }

    #[tokio::test]
    async fn stream_returns_official_chunks() {
        // 报文取自官方“智能生成检索语句-流式调用”示例的首尾两段。
        let body = concat!(
            "id: 1\n",
            r#"data: {"RequestId":"r","Id":"c","Choices":[{"Delta":{"Content":"根据","Role":"assistant","ReasoningContent":null},"Index":0,"FinishReason":null}],"Created":1775103178,"Model":"text2sql","Object":"chat.completion.chunk","Usage":{}}"#,
            "\n\nid: 72\n",
            r#"data: {"RequestId":"r","Id":"c","Choices":[{"Delta":{"Content":null,"Role":null,"ReasoningContent":null},"Index":0,"FinishReason":"stop"}],"Created":1775103181,"Model":"text2sql","Object":"chat.completion.chunk","Usage":{"PromptTokens":12482,"CompletionTokens":175,"TotalTokens":12657}}"#,
            "\n\n",
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(header("x-tc-action", "ChatCompletions"))
            .and(header("x-tc-region", "ap-guangzhou"))
            .and(body_partial_json(serde_json::json!({"Stream": true})))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("X-TC-RequestId", "req-1")
                    .set_body_raw(body, "text/event-stream"),
            )
            .expect(1)
            .mount(&server)
            .await;

        let mut stream = mock_client(&server)
            .chat_completions_stream(request())
            .await
            .unwrap();
        assert_eq!(stream.request_id(), Some("req-1"));

        let first = stream.next_event().await.unwrap().unwrap();
        let delta = first.choices[0].delta.as_ref().unwrap();
        assert_eq!(delta.content.as_deref(), Some("根据"));
        assert_eq!(first.choices[0].finish_reason, None);

        let last = stream.next_event().await.unwrap().unwrap();
        assert_eq!(last.choices[0].finish_reason.as_deref(), Some("stop"));
        assert_eq!(last.usage.unwrap().total_tokens, Some(12657));
        assert!(stream.next_event().await.unwrap().is_none());
    }

    #[tokio::test]
    async fn non_stream_call_uses_ai_endpoint_and_rejects_stream_flag() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Response": {
                    "RequestId": "req-1",
                    "Choices": [{"FinishReason": "stop", "Message": {"Content": "ok"}}]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = mock_client(&server);

        let resp = client.chat_completions(request()).await.unwrap();
        let message = resp.choices[0].message.as_ref().unwrap();
        assert_eq!(message.content.as_deref(), Some("ok"));

        let mut streaming = request();
        streaming.stream = Some(true);
        assert!(matches!(
            client.chat_completions(streaming).await,
            Err(SdkError::InvalidParameter { .. })
        ));
    }
}
