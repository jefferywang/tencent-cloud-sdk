//! 异步拉取（Fetch Task）类型
//!
//! 官方文档：
//! - 概述：<https://cloud.tencent.com/document/product/436/53421>
//! - 发起：<https://cloud.tencent.com/document/product/436/53420>
//! - 查询：<https://cloud.tencent.com/document/product/436/53418>

use bon::Builder;
use bytes::Bytes;
use http::HeaderMap;
use serde::{Deserialize, Serialize};

use crate::{CosError, CosResult, ErrorResponse, FromHttpResponse, Validate, ensure_non_empty_str};

/// PUT FetchTask（发起离线回源）请求体
///
/// Host 为 `{region}.migration.myqcloud.com`，路径 `/{bucket}/`。
#[derive(Debug, Clone, Serialize, Builder)]
#[builder(on(String, into))]
pub struct PutFetchTaskOptions {
    /// 源站资源地址（需自行 URL 编码；官方文档标明不支持 HTTPS）
    #[serde(rename = "Url")]
    pub url: String,

    /// 写入 COS 的对象键（无需 URL 编码）
    #[serde(rename = "Key")]
    pub key: String,

    /// 文件 MD5 校验值
    #[serde(rename = "MD5", skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,

    /// 是否跳过同名文件
    #[serde(rename = "IgnoreSameKey", skip_serializing_if = "Option::is_none")]
    pub ignore_same_key: Option<bool>,

    /// 同名对象处理：`ignore` 跳过，`override` 覆盖
    #[serde(rename = "OnKeyExist", skip_serializing_if = "Option::is_none")]
    pub on_key_exist: Option<String>,

    /// 拉取成功回调地址
    #[serde(rename = "SuccessCallbackUrl", skip_serializing_if = "Option::is_none")]
    pub success_callback_url: Option<String>,

    /// 拉取失败回调地址
    #[serde(rename = "FailureCallbackUrl", skip_serializing_if = "Option::is_none")]
    pub failure_callback_url: Option<String>,
}

impl Validate for PutFetchTaskOptions {
    fn validate(&self) -> crate::CosResult<()> {
        ensure_non_empty_str(&self.url, "Url")?;
        ensure_non_empty_str(&self.key, "Key")?;
        Ok(())
    }
}

/// PUT FetchTask 响应
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PutFetchTaskResult {
    /// 请求状态码（成功一般为 `0`）
    #[serde(default)]
    pub code: Option<i64>,

    /// 请求信息
    #[serde(default)]
    pub message: Option<String>,

    /// 请求唯一标识
    #[serde(default, rename = "request_id")]
    pub request_id: Option<String>,

    /// 任务细节
    #[serde(default, alias = "Data")]
    pub data: PutFetchTaskData,
}

/// PUT FetchTask 响应中的 `data`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PutFetchTaskData {
    /// 回源任务 ID，用于 [`ObjectService::get_fetch_task`](crate::object::ObjectService::get_fetch_task)
    #[serde(default, rename = "taskid", alias = "taskId")]
    pub task_id: String,
}

/// GET FetchTask 响应
#[derive(Debug, Clone, Default, Deserialize)]
pub struct GetFetchTaskResult {
    /// 请求状态码（成功一般为 `0`）
    #[serde(default)]
    pub code: Option<i64>,

    /// 请求信息
    #[serde(default)]
    pub message: Option<String>,

    /// 请求唯一标识
    #[serde(default, rename = "request_id")]
    pub request_id: Option<String>,

    /// 任务进度细节
    #[serde(default, alias = "Data")]
    pub data: GetFetchTaskData,
}

/// GET FetchTask 响应中的 `data`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct GetFetchTaskData {
    /// 任务错误码（失败时）
    #[serde(default)]
    pub code: Option<String>,

    /// 任务错误信息（JSON 字段名为 `msg`）
    #[serde(default, rename = "msg")]
    pub message: Option<String>,

    /// 回源拉取进度（0–100）
    #[serde(default)]
    pub percent: Option<i32>,

    /// 任务状态（如 `TASK_SUCCESS` / `TASK_FAILED` / `TASK_WORKING`）
    #[serde(default)]
    pub status: Option<String>,
}

impl FromHttpResponse for PutFetchTaskResult {
    fn from_http(status: u16, _: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let result: Self = serde_json::from_slice(&body)?;
        ensure_fetch_code(
            status,
            result.code,
            result.message.as_deref(),
            result.request_id.as_deref(),
        )?;
        Ok(result)
    }
}

impl FromHttpResponse for GetFetchTaskResult {
    fn from_http(status: u16, _: &HeaderMap, body: Bytes) -> CosResult<Self> {
        let result: Self = serde_json::from_slice(&body)?;
        ensure_fetch_code(
            status,
            result.code,
            result.message.as_deref(),
            result.request_id.as_deref(),
        )?;
        Ok(result)
    }
}

/// Fetch 接口在 HTTP 200 时仍可能用业务 `code != 0` 表示失败。
/// `code` 缺失视为成功；`GetFetchTask` 的 `data.status = TASK_FAILED` 仍是一次成功查询。
fn ensure_fetch_code(
    status: u16,
    code: Option<i64>,
    message: Option<&str>,
    request_id: Option<&str>,
) -> CosResult<()> {
    match code {
        Some(0) | None => Ok(()),
        Some(code) => Err(CosError::Server(Box::new(ErrorResponse {
            code: code.to_string(),
            message: message.unwrap_or_default().to_string(),
            resource: String::new(),
            request_id: request_id.unwrap_or_default().to_string(),
            trace_id: String::new(),
            status_code: status,
        }))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_put_fetch_task_from_http_rejects_nonzero_code() {
        let body = Bytes::from_static(
            br#"{"code":1,"message":"failed","request_id":"rid","data":{"taskid":""}}"#,
        );
        let err = PutFetchTaskResult::from_http(200, &HeaderMap::new(), body).unwrap_err();
        match err {
            CosError::Server(resp) => {
                assert_eq!(resp.code, "1");
                assert_eq!(resp.message, "failed");
                assert_eq!(resp.request_id, "rid");
                assert_eq!(resp.status_code, 200);
            }
            other => panic!("expected CosError::Server, got {other:?}"),
        }
    }

    #[test]
    fn test_get_fetch_task_from_http_allows_task_failed_when_code_zero() {
        let body = Bytes::from_static(
            br#"{"code":0,"message":"SUCCESS","request_id":"rid","data":{"status":"TASK_FAILED","percent":0}}"#,
        );
        let result = GetFetchTaskResult::from_http(200, &HeaderMap::new(), body).unwrap();
        assert_eq!(result.data.status.as_deref(), Some("TASK_FAILED"));
    }

    #[test]
    fn test_get_fetch_task_from_http_rejects_nonzero_code() {
        let body = Bytes::from_static(br#"{"code":-1,"message":"no such task","data":{}}"#);
        let err = GetFetchTaskResult::from_http(200, &HeaderMap::new(), body).unwrap_err();
        match err {
            CosError::Server(resp) => {
                assert_eq!(resp.code, "-1");
                assert_eq!(resp.message, "no such task");
            }
            other => panic!("expected CosError::Server, got {other:?}"),
        }
    }
}
