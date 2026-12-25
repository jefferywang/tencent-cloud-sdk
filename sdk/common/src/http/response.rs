use std::ops::Deref;

use serde::{Deserialize, Deserializer, Serialize, de};

use crate::{SdkError, SdkResult};

/// 腾讯云 TC3 API 成功响应包装，保留业务数据与服务端 `RequestId`。
///
/// 实现了 [`Deref`] 指向内部业务数据 `T`，可直接访问业务字段。
/// 需要审计或排查工单时通过 [`SdkResponse::request_id`] 获取 `RequestId`；
/// 需要整个业务对象时通过 [`SdkResponse::data`] 借用，或通过
/// [`SdkResponse::into_inner`] / [`SdkResponse::into_parts`] 拆包。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SdkResponse<T> {
    data: T,
    request_id: String,
}

impl<T> SdkResponse<T> {
    /// 构造携带 `request_id` 的响应包装。
    pub fn new(data: T, request_id: String) -> Self {
        Self { data, request_id }
    }

    /// 获取服务端返回的 `RequestId`。
    pub fn request_id(&self) -> &str {
        &self.request_id
    }

    /// 借用内部业务数据。
    pub fn data(&self) -> &T {
        &self.data
    }

    /// 消费包装并返回内部业务数据。
    pub fn into_inner(self) -> T {
        self.data
    }

    /// 消费包装并返回 `(data, request_id)`。
    pub fn into_parts(self) -> (T, String) {
        (self.data, self.request_id)
    }
}

impl<T> Deref for SdkResponse<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

/// 腾讯云 API 响应外壳，对应 JSON 根对象里的 `Response`。
#[derive(Debug, Deserialize)]
#[serde(
    rename_all = "PascalCase",
    bound(deserialize = "T: de::DeserializeOwned")
)]
pub struct BaseResponse<T> {
    /// `Response` 对象内容。
    pub response: ApiResponse<T>,
}

/// API响应 Response 内容
///
/// JSON 只解析一次。先读取 `RequestId` 与 `Error`；若无 `Error`，再将同一对象转为 `T`，
/// 避免 `#[serde(flatten)] Option<T>` 静默吞掉字段解析错误。
#[derive(Debug)]
pub struct ApiResponse<T> {
    /// 请求ID(Request ID)
    pub request_id: String,

    /// 错误信息(Error Message)
    pub error: Option<ApiError>,

    /// 实际数据
    pub data: Option<T>,
}

impl<'de, T> Deserialize<'de> for ApiResponse<T>
where
    T: de::DeserializeOwned,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let obj = value
            .as_object()
            .ok_or_else(|| de::Error::custom("expected Response to be a JSON object"))?;

        let request_id = obj
            .get("RequestId")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| de::Error::missing_field("RequestId"))?
            .to_owned();

        let error = match obj.get("Error") {
            Some(err_val) if !err_val.is_null() => {
                let api_err: ApiError =
                    serde_json::from_value(err_val.clone()).map_err(de::Error::custom)?;
                Some(api_err)
            }
            _ => None,
        };

        if error.is_some() {
            return Ok(Self {
                request_id,
                error,
                data: None,
            });
        }

        let data: T = serde_json::from_value(value).map_err(de::Error::custom)?;
        Ok(Self {
            request_id,
            error: None,
            data: Some(data),
        })
    }
}

/// 云 API 业务错误，对应响应里的 `Error` 对象。
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ApiError {
    /// 业务错误码，例如 `AuthFailure.SignatureFailure`。
    pub code: String,
    /// 业务错误信息。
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

    /// 拆出业务数据和 `RequestId`。
    ///
    /// 若响应含 `Error`，返回 [`SdkError::ApiError`]；若缺少业务数据，返回 [`SdkError::Unknown`]。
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

    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct NestedResponse {
        instance: NestedInstance,
    }

    #[derive(Debug, Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct NestedInstance {
        instance_id: String,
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

    #[test]
    fn test_nested_response_deserialize() -> Result<()> {
        let json = r#"{"Response":{"Instance":{"InstanceId":"ins-1"},"RequestId":"rid-nested"}}"#;
        let response: BaseResponse<NestedResponse> = serde_json::from_str(json)?;
        assert!(!response.is_error());
        assert_eq!(response.get_request_id(), "rid-nested");
        assert_eq!(response.get_data().unwrap().instance.instance_id, "ins-1");
        Ok(())
    }

    #[derive(Debug, PartialEq)]
    struct PayloadWithDataField {
        data: Vec<u32>,
        total_count: u32,
    }

    #[test]
    fn sdk_response_accessors_and_deref_reach_business_fields() {
        let resp = SdkResponse::new(
            PayloadWithDataField {
                data: vec![1, 2],
                total_count: 2,
            },
            "rid-wrap".to_string(),
        );

        assert_eq!(resp.request_id(), "rid-wrap");
        assert_eq!(resp.data().total_count, 2);
        assert_eq!(resp.data().data, vec![1, 2]);
        assert_eq!((*resp).data, vec![1, 2]);
        assert_eq!(resp.total_count, 2);

        let (data, request_id) = resp.into_parts();
        assert_eq!(request_id, "rid-wrap");
        assert_eq!(
            data,
            PayloadWithDataField {
                data: vec![1, 2],
                total_count: 2,
            }
        );
    }

    #[test]
    fn sdk_response_into_inner_returns_business_data() {
        let resp = SdkResponse::new(
            PayloadWithDataField {
                data: vec![9],
                total_count: 1,
            },
            "rid-inner".to_string(),
        );
        assert_eq!(
            resp.into_inner(),
            PayloadWithDataField {
                data: vec![9],
                total_count: 1,
            }
        );
    }
}
