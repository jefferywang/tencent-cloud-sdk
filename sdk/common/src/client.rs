use bon::Builder;
use getset::Getters;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{
    BaseResponse, ClientProfile, Credential, HttpProfile, Region, SdkRequest, SdkResult,
    utils::get_host,
};

/// 客户端(Client)
#[derive(Debug, Builder, Getters)]
#[getset(get = "pub(crate)")]
#[builder(finish_fn = build_internal)]
#[allow(dead_code)]
pub struct SdkClient {
    /// 默认区域(Region)：当请求未指定 region 时使用
    region: Option<Region>,

    /// http 客户端
    #[builder(default = default_http_client())]
    http_client: reqwest::Client,

    #[builder(default)]
    http_profile: HttpProfile,

    #[builder(default)]
    client_profile: ClientProfile,

    /// 腾讯云 AK/SK
    credential: Credential,

    /// 请求地址(Request Endpoint)
    #[builder(into)]
    endpoint: String,

    /// 备份地址(Backup Endpoint)
    backup_endpoint: Option<String>,

    /// API 网关地址(API Gateway Endpoint)
    apigw_endpoint: Option<String>,

    #[builder(into)]
    client_name: String,
}

/// 默认 reqwest HTTP 客户端
pub fn default_http_client() -> reqwest::Client {
    reqwest::Client::new()
}

impl SdkClient {
    /// 执行请求
    pub async fn execute<T, R>(&self, request: SdkRequest<T>) -> SdkResult<R>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        let res = self.execute_raw(request).await?;

        res.into()
    }

    /// 执行请求
    pub async fn execute_raw<T, R>(&self, request: SdkRequest<T>) -> SdkResult<BaseResponse<R>>
    where
        T: Serialize + Send,
        R: DeserializeOwned + Send,
    {
        let body = serde_json::to_vec(request.payload())?;
        let headers = self.get_auth_headers(&request, &body)?;
        let res = self
            .http_client
            .post(self.get_url())
            .headers(headers)
            .body(body)
            .timeout(*self.http_profile.req_timeout())
            .send()
            .await?
            .json::<BaseResponse<R>>()
            .await?;
        Ok(res)
    }
}

// 自定义 build：在 bon 的 build_internal 之后做后处理
impl<S: sdk_client_builder::IsComplete> SdkClientBuilder<S> {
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
        Credential, HttpProfile, Schema, SdkClient, SdkError, SdkRequest, SdkResult,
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
        let resp: DemoResponse = client.execute(build_request()).await.expect("ok");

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
        let result: SdkResult<DemoResponse> = client.execute(build_request()).await;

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
        let result: SdkResult<DemoResponse> = client.execute(build_request()).await;

        // 当前实现：500 的非 JSON body 会导致 reqwest 反序列化失败 → SdkError::HttpError
        assert!(
            matches!(result, Err(SdkError::HttpError(_))),
            "expected HttpError, got: {result:?}"
        );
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

        let result: SdkResult<DemoResponse> = client.execute(build_request()).await;
        assert!(
            matches!(result, Err(SdkError::HttpError(ref e)) if e.is_timeout()),
            "expected timeout error, got: {result:?}"
        );
    }

    /// 场景 5：响应缺失业务数据（Response 既无 Error 也无 data）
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
        let result: SdkResult<DemoResponse> = client.execute(build_request()).await;
        assert!(matches!(result, Err(SdkError::Unknown(_))));
    }
}
