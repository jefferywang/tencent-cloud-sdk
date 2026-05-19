use serde::Deserialize;

use crate::{SdkError, SdkResult};

/// 腾讯云 API 响应
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BaseResponse<T> {
    pub response: ApiResponse<T>,
}

/// API响应 Response 内容
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ApiResponse<T> {
    /// 请求ID(Request ID)
    pub request_id: String,

    /// 错误信息(Error Message)
    pub error: Option<ApiError>,

    /// 实际数据
    #[serde(flatten)]
    pub data: Option<T>,
}

/// API 错误信息
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl<T> BaseResponse<T> {
    /// 获取请求ID
    pub fn get_request_id(&self) -> &str {
        self.response.request_id.as_str()
    }

    /// 判断是否是错误
    pub fn is_error(&self) -> bool {
        self.response.error.is_some()
    }

    /// 获取错误信息
    pub fn get_error(&self) -> Option<&ApiError> {
        self.response.error.as_ref()
    }

    /// 获取错误码
    pub fn get_error_code(&self) -> Option<&str> {
        self.get_error().map(|e| e.code.as_str())
    }

    /// 获取错误信息
    pub fn get_error_message(&self) -> Option<&str> {
        self.get_error().map(|e| e.message.as_str())
    }

    /// 获取信息
    pub fn get_data(&self) -> Option<&T> {
        self.response.data.as_ref()
    }

    // 转为携带请求 id 的 inner
    pub fn into_inner_with_request_id(self) -> SdkResult<(T, String)> {
        let inner = self.response;
        let request_id = inner.request_id;

        if let Some(api_err) = inner.error {
            return Err(SdkError::ApiError {
                code: api_err.code,
                message: api_err.message,
                request_id,
            });
        }

        inner
            .data
            .map(|data| (data, request_id.clone()))
            .ok_or_else(|| SdkError::Unknown(format!("empty response, request_id={request_id}")))
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::*;

    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct TestResponse {
        total_count: u32,
        instance_status_set: Vec<String>,
    }

    #[test]
    fn test_error_response_deserialize() -> Result<()> {
        let json = r#"{"Response":{"Error":{"Code":"AuthFailure.SignatureFailure","Message":"The provided credentials could not be validated. Please check your signature is correct."},"RequestId":"ed93f3cb-f35e-473f-b9f3-0d451b8b79c6"}}"#;
        let response: BaseResponse<TestResponse> = serde_json::from_str(json)?;
        assert!(response.is_error());
        assert_eq!(
            response.get_error_code().unwrap(),
            "AuthFailure.SignatureFailure"
        );
        assert_eq!(
            response.get_error_message().unwrap(),
            "The provided credentials could not be validated. Please check your signature is correct."
        );
        assert_eq!(
            response.get_request_id(),
            "ed93f3cb-f35e-473f-b9f3-0d451b8b79c6"
        );

        Ok(())
    }

    #[test]
    fn test_success_response_deserialize() -> Result<()> {
        let json = r#"{"Response":{"TotalCount":0,"InstanceStatusSet":[],"RequestId":"b5b41468-520d-4192-b42f-595cc34b6c1c"}}"#;
        let response: BaseResponse<TestResponse> = serde_json::from_str(json)?;
        assert!(!response.is_error());
        assert_eq!(
            response.get_request_id(),
            "b5b41468-520d-4192-b42f-595cc34b6c1c"
        );
        assert_eq!(response.get_data().unwrap().total_count, 0);
        assert_eq!(
            response.get_data().unwrap().instance_status_set,
            Vec::<String>::new()
        );

        Ok(())
    }
}
