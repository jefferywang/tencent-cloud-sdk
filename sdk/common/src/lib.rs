mod backoff;
mod client;
mod credential;
mod error;
mod http;
mod language;
mod macros;
mod method;
mod models;
mod profile;
mod region;
mod schema;
mod sign;
mod sign_method;
mod utils;

pub use backoff::{BackoffFn, constant_backoff, exponential_backoff};
pub use client::SdkClient;
pub use credential::{Credential, CredentialHandle};
pub use error::SdkError;
pub use http::{ApiError, ApiResponse, BaseResponse, SdkRequest, SdkResponse};
pub use language::Language;
pub use method::ReqMethod;
pub use models::EmptyData;
pub use profile::{ClientProfile, HttpProfile};
pub use region::Region;
pub use reqwest;
pub use schema::Schema;
pub use sign_method::SignMethod;

/// SDK Result 结果(Result type for all SDK operations)
pub type SdkResult<T> = Result<T, SdkError>;

/// Convert BaseResponse to SdkResult<SdkResponse<T>>
impl<T> From<BaseResponse<T>> for SdkResult<SdkResponse<T>> {
    fn from(response: BaseResponse<T>) -> Self {
        let inner = response.response;
        let request_id = inner.request_id;
        if let Some(error) = inner.error {
            Err(SdkError::ApiError {
                code: error.code,
                message: error.message,
                request_id,
            })
        } else if let Some(data) = inner.data {
            Ok(SdkResponse::new(data, request_id))
        } else {
            Err(SdkError::Unknown(format!(
                "BaseResponse No data, request_id={request_id}"
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "PascalCase")]
    #[allow(unused)]
    struct TestResponse {
        total_count: u32,
        instance_status_set: Vec<String>,
    }

    #[test]
    fn test_error_response_into() -> Result<()> {
        let json = r#"{"Response":{"Error":{"Code":"AuthFailure.SignatureFailure","Message":"The provided credentials could not be validated. Please check your signature is correct."},"RequestId":"ed93f3cb-f35e-473f-b9f3-0d451b8b79c6"}}"#;
        let response: BaseResponse<TestResponse> = serde_json::from_str(json)?;

        let result: SdkResult<SdkResponse<TestResponse>> = response.into();
        assert!(result.is_err());

        Ok(())
    }

    #[test]
    fn test_success_response_into() -> Result<()> {
        let json = r#"{"Response":{"TotalCount":0,"InstanceStatusSet":[],"RequestId":"b5b41468-520d-4192-b42f-595cc34b6c1c"}}"#;
        let response: BaseResponse<TestResponse> = serde_json::from_str(json)?;

        let result: SdkResult<SdkResponse<TestResponse>> = response.into();
        let resp = result?;
        assert_eq!(resp.total_count, 0);
        assert_eq!(resp.request_id(), "b5b41468-520d-4192-b42f-595cc34b6c1c");

        Ok(())
    }

    /// 覆盖缺少业务必填字段时直接返回真实 serde_json::Error（不再吞错）。
    #[test]
    fn test_empty_response_into() -> Result<()> {
        let json = r#"{"Response":{"RequestId":"00000000-0000-0000-0000-000000000000"}}"#;
        let err = serde_json::from_str::<BaseResponse<TestResponse>>(json).unwrap_err();
        assert!(err.to_string().contains("TotalCount"));
        Ok(())
    }
}
