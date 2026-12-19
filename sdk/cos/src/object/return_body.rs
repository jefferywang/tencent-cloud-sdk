//! ReturnBody：上传时在响应中带回对象信息
//!
//! 官方文档：<https://cloud.tencent.com/document/product/436/97529>
//!
//! 适用于 PUT Object、POST Object、Complete Multipart Upload。

use base64::Engine;
use bytes::Bytes;

use crate::{CosError, CosResult, ErrorResponse};

/// 将 ReturnBody JSON 模板编码为 `x-cos-return-body` 请求头/表单字段所需的 Base64 字符串。
///
/// 模板示例：
/// ```json
/// {"bucket":"${bucket}","key":"${object}","size":"${size}","mime_type":"${mimeType}"}
/// ```
///
/// 编码使用标准 Base64（与官方 API 示例一致）。
pub fn encode_return_body(json_template: impl AsRef<[u8]>) -> String {
    base64::engine::general_purpose::STANDARD.encode(json_template.as_ref())
}

/// 解码 Complete Multipart Upload 中 `ReturnBodyResult.ReturnBody` 的 Base64 JSON。
pub fn decode_return_body(encoded: &str) -> CosResult<serde_json::Value> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .map_err(|e| CosError::InvalidParameter(format!("invalid return body base64: {e}")))?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// PUT / POST Object 携带 ReturnBody 时的解析结果
///
/// - 上传始终视为成功（HTTP 2xx，含 203）
/// - [`Ok`](Self::Ok)：ReturnBody 计算成功，正文为替换变量后的 JSON
/// - [`Failed`](Self::Failed)：HTTP 203，上传成功但 ReturnBody 失败
#[derive(Debug, Clone)]
pub enum ReturnBodyOutcome {
    /// ReturnBody 成功，值为用户模板中自定义 key 对应的 JSON 对象
    Ok(serde_json::Value),
    /// ReturnBody 失败（上传仍成功）
    Failed {
        /// 错误码，例如 `GetReturnBodyFailed`
        code: String,
        /// 错误信息
        message: String,
    },
}

impl ReturnBodyOutcome {
    /// 成功时返回 JSON；失败时返回 `None`
    pub fn as_value(&self) -> Option<&serde_json::Value> {
        match self {
            Self::Ok(v) => Some(v),
            Self::Failed { .. } => None,
        }
    }

    /// 是否计算成功
    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok(_))
    }
}

/// PUT/POST ReturnBody 响应体的类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReturnBodyKind {
    Json,
    Xml,
    Other,
}

/// 按 Content-Type 判断 ReturnBody 类型；头缺失或无法识别时回退到正文形态。
///
/// 官方 ReturnBody 成功示例未给出 Content-Type，缺头时按正文形态判断。
fn classify_return_body(content_type: Option<&str>, trimmed: &[u8]) -> ReturnBodyKind {
    if crate::is_json_media_type(content_type) {
        return ReturnBodyKind::Json;
    }
    if crate::is_xml_media_type(content_type) {
        return ReturnBodyKind::Xml;
    }
    if trimmed.starts_with(b"{") || trimmed.starts_with(b"[") {
        ReturnBodyKind::Json
    } else if trimmed.starts_with(b"<") {
        ReturnBodyKind::Xml
    } else {
        ReturnBodyKind::Other
    }
}

/// 从 PUT/POST 响应解析 ReturnBody
///
/// 优先按 `Content-Type` 区分 JSON / XML；头缺失或无法识别时回退到正文形态。
///
/// - 空 body → `None`
/// - JSON → [`ReturnBodyOutcome::Ok`]
/// - XML `<Error>`（常见于 HTTP 203）→ [`ReturnBodyOutcome::Failed`]
/// - 其它 XML（如 `<PostResponse>`）→ `None`
pub(crate) fn parse_put_post_return_body(
    status_code: u16,
    content_type: Option<&str>,
    body: &Bytes,
) -> CosResult<Option<ReturnBodyOutcome>> {
    if body.is_empty() {
        return Ok(None);
    }

    let trimmed = trim_ascii(body);
    if trimmed.is_empty() {
        return Ok(None);
    }

    match classify_return_body(content_type, trimmed) {
        ReturnBodyKind::Json => {
            let value: serde_json::Value = serde_json::from_slice(trimmed)?;
            Ok(Some(ReturnBodyOutcome::Ok(value)))
        }
        ReturnBodyKind::Xml => parse_return_body_xml(status_code, trimmed),
        ReturnBodyKind::Other if status_code == 203 => Ok(Some(ReturnBodyOutcome::Failed {
            code: "GetReturnBodyFailed".into(),
            message: String::from_utf8_lossy(trimmed).into_owned(),
        })),
        ReturnBodyKind::Other => Ok(None),
    }
}

/// 仅把根元素为 `<Error>` 的 XML 视为 ReturnBody 失败。
///
/// `success_action_status=201` 的 `<PostResponse>` 也是 XML，不能按 Error 解析。
fn parse_return_body_xml(status_code: u16, trimmed: &[u8]) -> CosResult<Option<ReturnBodyOutcome>> {
    if crate::is_cos_error_xml(trimmed) {
        match quick_xml::de::from_reader::<_, ErrorResponse>(trimmed) {
            Ok(err) => {
                return Ok(Some(ReturnBodyOutcome::Failed {
                    code: if err.code.is_empty() {
                        "GetReturnBodyFailed".into()
                    } else {
                        err.code
                    },
                    message: err.message,
                }));
            }
            Err(_) if status_code == 203 => {
                return Ok(Some(ReturnBodyOutcome::Failed {
                    code: "GetReturnBodyFailed".into(),
                    message: String::from_utf8_lossy(trimmed).into_owned(),
                }));
            }
            Err(e) => return Err(CosError::Xml(e)),
        }
    }
    if status_code == 203 {
        return Ok(Some(ReturnBodyOutcome::Failed {
            code: "GetReturnBodyFailed".into(),
            message: String::from_utf8_lossy(trimmed).into_owned(),
        }));
    }
    Ok(None)
}

fn trim_ascii(body: &Bytes) -> &[u8] {
    let mut s = body.as_ref();
    while let Some((b, rest)) = s.split_first() {
        if b.is_ascii_whitespace() {
            s = rest;
        } else {
            break;
        }
    }
    while let Some((b, rest)) = s.split_last() {
        if b.is_ascii_whitespace() {
            s = rest;
        } else {
            break;
        }
    }
    s
}

/// Complete Multipart Upload 中的 ReturnBody 结果
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/97529>
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ReturnBodyResult {
    /// `200`：获取成功；`203`：上传成功但 ReturnBody 失败
    #[serde(rename = "Status", default)]
    pub status: u16,

    /// Status 为 203 时的错误信息
    #[serde(rename = "Error", default)]
    pub error: Option<ReturnBodyError>,

    /// Status 为 200 时，ReturnBody JSON 的 Base64 编码
    #[serde(rename = "ReturnBody", default)]
    pub return_body: Option<String>,
}

impl ReturnBodyResult {
    /// 是否获取成功（`status == 200`）
    pub fn is_ok(&self) -> bool {
        self.status == 200
    }

    /// 解码 `return_body` 字段为 JSON；失败或缺失时返回 `None`
    pub fn decoded_json(&self) -> CosResult<Option<serde_json::Value>> {
        match &self.return_body {
            Some(encoded) if !encoded.is_empty() => Ok(Some(decode_return_body(encoded)?)),
            _ => Ok(None),
        }
    }
}

/// ReturnBody 获取失败时的错误节点
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ReturnBodyError {
    /// 错误码，例如 `GetReturnBodyFailed`
    #[serde(rename = "Code", default)]
    pub code: String,

    /// 错误信息
    #[serde(rename = "Message", default)]
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_return_body_matches_doc_example() {
        // 官方文档案例（无多余空格的紧凑 JSON）
        let json = r#"{"bucket":"${bucket}","key":"${object}","filesize":"${size}","mime_type":"${mimeType}"}"#;
        let encoded = encode_return_body(json);
        assert_eq!(
            encoded,
            "eyJidWNrZXQiOiIke2J1Y2tldH0iLCJrZXkiOiIke29iamVjdH0iLCJmaWxlc2l6ZSI6IiR7c2l6ZX0iLCJtaW1lX3R5cGUiOiIke21pbWVUeXBlfSJ9"
        );
    }

    #[test]
    fn test_parse_json_ok() -> CosResult<()> {
        let body = Bytes::from_static(
            br#"{"bucket":"b-125","key":"a.jpg","myfilesize":"214513","height":"887"}"#,
        );
        let outcome =
            parse_put_post_return_body(200, Some("application/json"), &body)?.expect("outcome");
        match outcome {
            ReturnBodyOutcome::Ok(v) => {
                assert_eq!(v["bucket"], "b-125");
                assert_eq!(v["height"], "887");
            }
            other => panic!("expected Ok, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_parse_xml_error_203() -> CosResult<()> {
        let body = Bytes::from_static(
            br#"<Error>
                <Code>GetReturnBodyFailed</Code>
                <Message>Invalid return body params.</Message>
            </Error>"#,
        );
        let outcome =
            parse_put_post_return_body(203, Some("application/xml"), &body)?.expect("outcome");
        match outcome {
            ReturnBodyOutcome::Failed { code, message } => {
                assert_eq!(code, "GetReturnBodyFailed");
                assert_eq!(message, "Invalid return body params.");
            }
            other => panic!("expected Failed, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_parse_empty() -> CosResult<()> {
        assert!(parse_put_post_return_body(200, None, &Bytes::new())?.is_none());
        Ok(())
    }

    /// `success_action_status=201` 返回 `<PostResponse>`，不是 ReturnBody 失败。
    #[test]
    fn test_parse_post_response_xml_is_not_return_body_failure() -> CosResult<()> {
        let body = Bytes::from_static(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<PostResponse>
  <Location>http://examplebucket-1250000000.cos.ap-beijing.myqcloud.com/exampleobject</Location>
  <Bucket>examplebucket-1250000000</Bucket>
  <Key>exampleobject</Key>
  <ETag>"aa259a62513358f69e98e72e59856d88"</ETag>
</PostResponse>"#,
        );
        assert!(parse_put_post_return_body(201, Some("application/xml"), &body)?.is_none());
        Ok(())
    }

    #[test]
    fn test_parse_json_content_type_with_charset() -> CosResult<()> {
        let body = Bytes::from_static(br#"{"bucket":"b-125","key":"a.jpg"}"#);
        let outcome =
            parse_put_post_return_body(200, Some("application/json; charset=utf-8"), &body)?
                .expect("outcome");
        match outcome {
            ReturnBodyOutcome::Ok(v) => assert_eq!(v["key"], "a.jpg"),
            other => panic!("expected Ok, got {other:?}"),
        }
        Ok(())
    }

    /// 官方 ReturnBody 成功示例未给出 Content-Type，缺头时仍按 JSON 正文解析。
    #[test]
    fn test_parse_json_without_content_type() -> CosResult<()> {
        let body = Bytes::from_static(br#"{"bucket":"b-125","key":"a.jpg"}"#);
        let outcome = parse_put_post_return_body(200, None, &body)?.expect("outcome");
        match outcome {
            ReturnBodyOutcome::Ok(v) => assert_eq!(v["bucket"], "b-125"),
            other => panic!("expected Ok, got {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn test_return_body_result_xml_ok() -> CosResult<()> {
        let xml = r#"<ReturnBodyResult>
            <Status>200</Status>
            <ReturnBody>eyJhIjogImIifQ==</ReturnBody>
        </ReturnBodyResult>"#;
        let result: ReturnBodyResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.status, 200);
        assert!(result.error.is_none());
        let json = result.decoded_json()?.expect("json");
        assert_eq!(json["a"], "b");
        Ok(())
    }

    #[test]
    fn test_return_body_result_xml_failed() -> CosResult<()> {
        let xml = r#"<ReturnBodyResult>
            <Status>203</Status>
            <Error>
                <Code>GetReturnBodyFailed</Code>
                <Message>Invalid return body params.</Message>
            </Error>
        </ReturnBodyResult>"#;
        let result: ReturnBodyResult = quick_xml::de::from_str(xml)?;
        assert_eq!(result.status, 203);
        let err = result.error.as_ref().expect("error");
        assert_eq!(err.code, "GetReturnBodyFailed");
        assert!(result.decoded_json()?.is_none());
        Ok(())
    }

    #[test]
    fn test_complete_result_with_return_body() -> CosResult<()> {
        use crate::object::CompleteMultipartUploadResult;

        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <CompleteMultipartUploadResult>
            <Location>http://examplebucket-1250000000.cos.ap-beijing.myqcloud.com/exampleobject</Location>
            <Bucket>examplebucket-1250000000</Bucket>
            <Key>exampleobject</Key>
            <ETag>"aa259a62513358f69e98e72e59856d88-3"</ETag>
            <ReturnBodyResult>
                <Status>200</Status>
                <ReturnBody>eyJhIjogImIifQ==</ReturnBody>
            </ReturnBodyResult>
        </CompleteMultipartUploadResult>"#;
        let result: CompleteMultipartUploadResult = quick_xml::de::from_str(xml)?;
        let rb = result.return_body_result.expect("return_body_result");
        assert!(rb.is_ok());
        assert_eq!(rb.decoded_json()?.unwrap()["a"], "b");
        Ok(())
    }
}
