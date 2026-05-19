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
pub use credential::Credential;
pub use error::SdkError;
pub use http::{ApiError, ApiResponse, BaseResponse, SdkRequest};
pub use language::Language;
pub use method::ReqMethod;
pub use models::EmptyData;
pub use profile::{ClientProfile, HttpProfile};
pub use region::Region;
pub use schema::Schema;
pub use sign_method::SignMethod;

/// SDK Result 结果(Result type for all SDK operations)
pub type SdkResult<T> = Result<T, SdkError>;

/// Convert BaseResponse to SdkResult
impl<T> From<BaseResponse<T>> for SdkResult<T> {
    fn from(response: BaseResponse<T>) -> Self {
        let inner = response.response;
        if let Some(error) = inner.error {
            Err(SdkError::ApiError {
                code: error.code,
                message: error.message,
                request_id: inner.request_id,
            })
        } else if let Some(data) = inner.data {
            Ok(data)
        } else {
            Err(SdkError::Unknown("BaseResponse No data".to_string()))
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

        let result: SdkResult<TestResponse> = response.into();
        assert!(result.is_err());

        Ok(())
    }

    #[test]
    fn test_success_response_into() -> Result<()> {
        let json = r#"{"Response":{"TotalCount":0,"InstanceStatusSet":[],"RequestId":"b5b41468-520d-4192-b42f-595cc34b6c1c"}}"#;
        let response: BaseResponse<TestResponse> = serde_json::from_str(json)?;

        let result: SdkResult<TestResponse> = response.into();
        assert!(result.is_ok());

        Ok(())
    }

    /// 覆盖既无 Error 又无 Data 的兜底分支。
    #[test]
    fn test_empty_response_into() -> Result<()> {
        let json = r#"{"Response":{"RequestId":"00000000-0000-0000-0000-000000000000"}}"#;
        let response: BaseResponse<TestResponse> = serde_json::from_str(json)?;

        let result: SdkResult<TestResponse> = response.into();
        assert!(matches!(result, Err(SdkError::Unknown(_))));
        Ok(())
    }
}
