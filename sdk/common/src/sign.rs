use jiff::Timestamp;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HOST, HeaderMap, HeaderName};
use serde::Serialize;
use zeroize::Zeroizing;

use crate::{
    SdkClient, SdkError, SdkRequest, SdkResult,
    utils::{hmac_sha256, sha256_hex},
};

pub(crate) const CONTENT_TYPE_JSON: &str = "application/json";

/// TC3 签名中凭证范围使用的日期格式（UTC）
const SIGN_DATE_FORMAT: &str = "%Y-%m-%d";

/// 将时间戳格式化为签名所需的 UTC 日期字符串，如 `2026-05-25`
fn format_sign_date(time: Timestamp) -> String {
    time.strftime(SIGN_DATE_FORMAT).to_string()
}

impl SdkClient {
    // 获取请求地址
    #[allow(dead_code)]
    pub(crate) fn get_url(&self) -> String {
        self.get_url_for(self.endpoint())
    }

    pub(crate) fn get_url_for(&self, endpoint: &str) -> String {
        format!("{}://{}", self.http_profile().schema().as_str(), endpoint)
    }

    #[allow(dead_code)]
    pub(crate) fn get_auth_headers<T: Serialize>(
        &self,
        request: &SdkRequest<T>,
        body: &[u8],
    ) -> SdkResult<HeaderMap> {
        self.get_auth_headers_for(request, body, self.endpoint())
    }

    pub(crate) fn get_auth_headers_for<T: Serialize>(
        &self,
        request: &SdkRequest<T>,
        body: &[u8],
        endpoint: &str,
    ) -> SdkResult<HeaderMap> {
        self.get_auth_headers_at_for(request, Timestamp::now(), body, endpoint)
    }

    #[allow(dead_code)]
    pub(crate) fn get_auth_headers_at<T: Serialize>(
        &self,
        request: &SdkRequest<T>,
        time: Timestamp,
        body: &[u8],
    ) -> SdkResult<HeaderMap> {
        self.get_auth_headers_at_for(request, time, body, self.endpoint())
    }

    pub(crate) fn get_auth_headers_at_for<T: Serialize>(
        &self,
        request: &SdkRequest<T>,
        time: Timestamp,
        body: &[u8],
        endpoint: &str,
    ) -> SdkResult<HeaderMap> {
        let service = request.service().as_str();
        let timestamp = time.as_second().to_string();
        let date = format_sign_date(time);

        // 整次签名只读取一次凭证快照，避免热更新窗口内 SecretId / SecretKey / Token 错配。
        let credential = self.signing_credential()?;
        let mut headers =
            self.get_default_headers_for(request, &timestamp, endpoint, credential.as_ref())?;
        if *self.client_profile().unsigned_payload() {
            headers.insert("X-TC-Content-SHA256", "UNSIGNED-PAYLOAD".try_into()?);
        }

        if *request.skip_sign() {
            headers.insert(AUTHORIZATION, "SKIP".try_into()?);
            return Ok(headers);
        }

        let credential = credential.ok_or(SdkError::MissingCredential)?;

        // 拼接规范请求串
        let (canonical_request, signed_headers) = self.get_canonical_request_string_for(
            request.action().as_str(),
            request.content_type(),
            body,
            endpoint,
        )?;

        // 凭证范围
        let credential_scope = self.get_credential_scope(date.as_str(), service);

        // 拼接待签名字符串
        let string_to_sign = self.get_string_to_sign(
            timestamp.as_str(),
            credential_scope.as_str(),
            &canonical_request,
        )?;

        // 计算签名
        let signature = Self::get_signature(&credential, service, time, &string_to_sign)?;

        // 拼接 Authorization 头
        let authorization = self.get_authorization(
            credential.secret_id().as_str(),
            &credential_scope,
            &signed_headers,
            &signature,
        );
        headers.insert(AUTHORIZATION, authorization.try_into()?);

        Ok(headers)
    }

    /// 拼接 Authorization 头
    pub(crate) fn get_authorization(
        &self,
        secret_id: &str,
        credential_scope: &str,
        signed_headers: &str,
        signature: &str,
    ) -> String {
        format!(
            "TC3-HMAC-SHA256 Credential={}/{credential_scope}, SignedHeaders={signed_headers}, Signature={signature}",
            secret_id
        )
    }

    /// 凭证范围
    pub(crate) fn get_credential_scope(&self, date: &str, service: &str) -> String {
        format!("{}/{}/tc3_request", date, service)
    }

    /// 使用给定凭证快照计算签名。
    pub(crate) fn get_signature(
        credential: &crate::Credential,
        service: &str,
        time: Timestamp,
        string_to_sign: &str,
    ) -> SdkResult<String> {
        let secret_key = credential.secret_key().as_bytes();
        let mut tc3_key = Zeroizing::new(Vec::with_capacity(3 + secret_key.len()));
        tc3_key.extend_from_slice(b"TC3");
        tc3_key.extend_from_slice(secret_key);
        // 派生链上的中间密钥离开作用域后清零。
        let secret_date = hmac_sha256(&tc3_key, format_sign_date(time).as_bytes())?;
        let secret_service = hmac_sha256(&secret_date, service.as_bytes())?;
        let secret_signing = hmac_sha256(&secret_service, b"tc3_request")?;
        let signature = hmac_sha256(&secret_signing, string_to_sign.as_bytes())?;

        Ok(hex::encode(&*signature))
    }

    /// 拼接待签名字符串
    pub(crate) fn get_string_to_sign(
        &self,
        timestamp: &str,
        credential_scope: &str,
        canonical_request: &str,
    ) -> SdkResult<String> {
        Ok(format!(
            "{}\n{}\n{}\n{}",
            self.client_profile().sign_method().as_str(),
            timestamp,
            credential_scope,
            sha256_hex(canonical_request.as_bytes())
        ))
    }

    /// 拼接规范请求串
    #[allow(dead_code)]
    pub(crate) fn get_canonical_request_string(
        &self,
        action: &str,
        body: &[u8],
    ) -> SdkResult<(String, String)> {
        self.get_canonical_request_string_for(action, CONTENT_TYPE_JSON, body, self.endpoint())
    }

    pub(crate) fn get_canonical_request_string_for(
        &self,
        action: &str,
        content_type: &str,
        body: &[u8],
        endpoint: &str,
    ) -> SdkResult<(String, String)> {
        let http_method = "POST";
        let canonical_uri = "/";
        let canonical_query_string = "";
        let canonical_headers = format!(
            "content-type:{}\nhost:{}\nx-tc-action:{}\n",
            content_type.to_lowercase(),
            endpoint.to_lowercase(),
            action.to_lowercase()
        );
        let signed_headers = "content-type;host;x-tc-action";

        let hashed_payload = if *self.client_profile().unsigned_payload() {
            sha256_hex(b"UNSIGNED-PAYLOAD")
        } else {
            sha256_hex(body)
        };

        let result = format!(
            "{http_method}\n\
            {canonical_uri}\n\
            {canonical_query_string}\n\
            {canonical_headers}\n\
            {signed_headers}\n\
            {hashed_payload}"
        );
        Ok((result, signed_headers.to_string()))
    }

    #[allow(dead_code)]
    pub(crate) fn get_default_headers<T: Serialize>(
        &self,
        request: &SdkRequest<T>,
        timestamp: &str,
    ) -> SdkResult<HeaderMap> {
        let credential = self.signing_credential()?;
        self.get_default_headers_for(request, timestamp, self.endpoint(), credential.as_ref())
    }

    pub(crate) fn get_default_headers_for<T: Serialize>(
        &self,
        request: &SdkRequest<T>,
        timestamp: &str,
        endpoint: &str,
        credential: Option<&crate::Credential>,
    ) -> SdkResult<HeaderMap> {
        let mut headers = HeaderMap::new();
        // 附加请求头最先写入，SDK 生成的公共请求头随后覆盖同名项。
        if let Some(raw) = request.raw_body() {
            for (name, value) in raw.headers() {
                let name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| {
                    SdkError::InvalidParameter {
                        field: "raw_body.headers".into(),
                        message: format!("invalid header name: {name}"),
                    }
                })?;
                headers.insert(name, value.try_into()?);
            }
        }
        headers.insert(HOST, endpoint.try_into()?);
        headers.insert(CONTENT_TYPE, request.content_type().try_into()?);
        headers.insert("X-TC-Action", request.action().try_into()?);
        if let Some(region) = request.region().as_ref().or(self.region().as_ref()) {
            if region.as_str().trim().is_empty() {
                return Err(crate::SdkError::InvalidParameter {
                    field: "region".into(),
                    message: "region must not be empty".into(),
                });
            }
            headers.insert("X-TC-Region", region.to_string().try_into()?);
        }
        headers.insert("X-TC-Timestamp", timestamp.try_into()?);
        headers.insert("X-TC-Version", request.version().try_into()?);
        if let Some(token) = credential.and_then(|c| c.token()) {
            headers.insert("X-TC-Token", token.try_into()?);
        }
        headers.insert(
            "X-TC-Language",
            self.client_profile().language().as_str().try_into()?,
        );
        headers.insert(
            "X-TC-RequestClient",
            self.client_name().as_str().try_into()?,
        );
        Ok(headers)
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use crate::{Credential, Language, get_sdk_client_name};

    use super::*;

    const TIMESTAMP: Timestamp = Timestamp::constant(1779726184, 0);

    #[derive(Debug, Serialize)]
    #[serde(rename_all = "PascalCase")]
    struct DemoRequest {}

    fn get_client() -> SdkClient {
        SdkClient::builder()
            .maybe_region(None)
            .credential(
                Credential::builder()
                    .secret_id("AKID********************************")
                    .secret_key("********************************")
                    .build(),
            )
            .client_name(get_sdk_client_name!())
            .endpoint("cvm.tencentcloudapi.com")
            .build()
            .expect("test endpoint should be valid")
    }

    fn get_request() -> SdkRequest<DemoRequest> {
        SdkRequest::builder()
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .payload(DemoRequest {})
            .build()
    }

    #[test]
    fn test_get_default_headers() -> Result<()> {
        let client = get_client();
        let request = get_request();
        let headers =
            client.get_default_headers(&request, TIMESTAMP.as_second().to_string().as_str())?;

        assert_eq!(headers.get("Host").unwrap(), "cvm.tencentcloudapi.com");
        assert_eq!(headers.get("Content-Type").unwrap(), CONTENT_TYPE_JSON);
        assert_eq!(headers.get("X-TC-Action").unwrap(), "DescribeRegions");
        assert_eq!(headers.get("X-TC-Version").unwrap(), "2017-03-12");
        assert_eq!(
            headers.get("X-TC-Language").unwrap(),
            Language::ZhCN.as_str()
        );
        assert_eq!(
            headers.get("X-TC-RequestClient").unwrap(),
            get_sdk_client_name!().as_str()
        );

        Ok(())
    }

    #[test]
    fn raw_body_sets_content_type_and_cannot_override_sdk_headers() -> Result<()> {
        let client = get_client();
        let request: SdkRequest<DemoRequest> = SdkRequest::builder()
            .service("cls")
            .action("UploadLog")
            .version("2020-10-16")
            .raw_body(
                crate::RawBody::new("application/octet-stream", [1u8])
                    .with_header("X-CLS-TopicId", "topic-1")
                    .with_header("X-TC-Action", "Forged")
                    .with_header("Content-Type", "text/plain"),
            )
            .build();
        let headers =
            client.get_default_headers(&request, TIMESTAMP.as_second().to_string().as_str())?;
        assert_eq!(headers.get("X-CLS-TopicId").unwrap(), "topic-1");
        assert_eq!(headers.get("X-TC-Action").unwrap(), "UploadLog");
        assert_eq!(
            headers.get("Content-Type").unwrap(),
            "application/octet-stream"
        );

        let (canonical_request, _) = client.get_canonical_request_string_for(
            "UploadLog",
            request.content_type(),
            &[1],
            "cls.tencentcloudapi.com",
        )?;
        assert!(canonical_request.contains("content-type:application/octet-stream\n"));
        Ok(())
    }

    #[test]
    fn test_get_canonical_request_string() -> Result<()> {
        let client = get_client();
        let request = get_request();
        let action = request.action().as_str();
        let body = serde_json::to_vec(request.payload())?;
        let (canonical_request, signed_headers) =
            client.get_canonical_request_string(action, &body)?;
        let expected = r#"POST
/

content-type:application/json
host:cvm.tencentcloudapi.com
x-tc-action:describeregions

content-type;host;x-tc-action
44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"#;
        assert_eq!(canonical_request, expected);

        let hex = sha256_hex(canonical_request.as_bytes());
        assert_eq!(
            hex,
            "e1005524ea095c3336443cb1480843cab56ee836081866460a1e7d34b92dc5e6"
        );

        let service = request.service().as_str();
        let date = format_sign_date(TIMESTAMP);
        let timestamp = TIMESTAMP.as_second().to_string();
        let credential_scope =
            client.get_credential_scope(date.as_str(), request.service().as_str());
        let string_to_sign = client.get_string_to_sign(
            timestamp.as_str(),
            credential_scope.as_str(),
            &canonical_request,
        )?;
        let expected = r#"TC3-HMAC-SHA256
1779726184
2026-05-25/cvm/tc3_request
e1005524ea095c3336443cb1480843cab56ee836081866460a1e7d34b92dc5e6"#;
        assert_eq!(string_to_sign, expected);

        let signature = SdkClient::get_signature(
            &client.credential_handle().unwrap().snapshot(),
            service,
            TIMESTAMP,
            &string_to_sign,
        )?;
        assert_eq!(
            signature,
            "633d4422d618f2369dd0f1d9ee3b66425ab96fb47aaef5732937a0d28c1b1932"
        );

        let authorization = client.get_authorization(
            client
                .credential_handle()
                .unwrap()
                .snapshot()
                .secret_id()
                .as_str(),
            &credential_scope,
            &signed_headers,
            &signature,
        );
        let expected_authorization = "TC3-HMAC-SHA256 Credential=AKID********************************/2026-05-25/cvm/tc3_request, SignedHeaders=content-type;host;x-tc-action, Signature=633d4422d618f2369dd0f1d9ee3b66425ab96fb47aaef5732937a0d28c1b1932";

        assert_eq!(authorization, expected_authorization);

        let headers = client.get_auth_headers_at(&request, TIMESTAMP, &body)?;
        assert_eq!(headers.get("Host").unwrap(), "cvm.tencentcloudapi.com");
        assert_eq!(headers.get("Content-Type").unwrap(), "application/json");
        assert_eq!(headers.get("X-TC-Action").unwrap(), "DescribeRegions");
        assert_eq!(headers.get("X-TC-Version").unwrap(), "2017-03-12");
        assert_eq!(headers.get("X-TC-Language").unwrap(), "zh-CN");
        // 完整签名链路断言：时间已固定，签名必然等价于预计算结果
        assert_eq!(
            headers.get("Authorization").unwrap(),
            expected_authorization,
        );

        Ok(())
    }

    /// `Region::Custom` 应正常出现在 `X-TC-Region` header 中，且不影响签名 canonical headers。
    #[test]
    fn test_custom_region_in_signature_flow() -> Result<()> {
        use crate::Region;

        let client = get_client();
        let request = SdkRequest::builder()
            .region(Region::Custom("ap-mars".to_string()))
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .payload(DemoRequest {})
            .build();

        let body = serde_json::to_vec(request.payload())?;
        let headers =
            client.get_default_headers(&request, TIMESTAMP.as_second().to_string().as_str())?;

        // Custom region 透传到 X-TC-Region
        assert_eq!(headers.get("X-TC-Region").unwrap(), "ap-mars");

        // Canonical request 不含 region（按腾讯云 V3 规范，签名仅覆盖 content-type / host / x-tc-action）
        let (canonical, signed_headers) =
            client.get_canonical_request_string(request.action().as_str(), &body)?;
        assert!(!canonical.contains("ap-mars"));
        assert_eq!(signed_headers, "content-type;host;x-tc-action");

        Ok(())
    }

    /// 含控制字符的 Custom region 必须被 HeaderValue 拒绝，防止 HTTP header injection。
    #[test]
    fn test_custom_region_with_control_chars_returns_error() {
        use crate::{Region, SdkError};

        let client = get_client();
        let request = SdkRequest::builder()
            .region(Region::Custom("ap-mars\r\nX-Injected: evil".to_string()))
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .payload(DemoRequest {})
            .build();

        let err = client
            .get_default_headers(&request, TIMESTAMP.as_second().to_string().as_str())
            .expect_err("control chars should be rejected by HeaderValue");
        assert!(matches!(err, SdkError::InvalidHeaderValue(_)));
    }

    /// 空字符串 Custom region 在本地拒绝，不发往服务端。
    #[test]
    fn test_custom_region_empty_string_rejected() {
        use crate::{Region, SdkError};

        let client = get_client();
        let request = SdkRequest::builder()
            .region(Region::Custom(String::new()))
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .payload(DemoRequest {})
            .build();

        let err = client
            .get_default_headers(&request, TIMESTAMP.as_second().to_string().as_str())
            .expect_err("empty region should be rejected");
        assert!(matches!(
            err,
            SdkError::InvalidParameter { field, .. } if field == "region"
        ));
    }

    #[test]
    fn test_anonymous_client_skip_sign_and_missing_credential() -> Result<()> {
        let client = SdkClient::builder()
            .endpoint("sts.tencentcloudapi.com")
            .client_name("SDK_RUST_TEST")
            .build()?;

        let skip_req = SdkRequest::builder()
            .service("sts")
            .action("AssumeRoleWithWebIdentity")
            .version("2018-08-13")
            .payload(DemoRequest {})
            .skip_sign(true)
            .build();

        let body = serde_json::to_vec(skip_req.payload())?;
        let headers = client.get_auth_headers_at(&skip_req, TIMESTAMP, &body)?;
        assert_eq!(headers.get(AUTHORIZATION).unwrap(), "SKIP");

        let signed_req = SdkRequest::builder()
            .service("sts")
            .action("GetCallerIdentity")
            .version("2018-08-13")
            .payload(DemoRequest {})
            .build();
        let err = client
            .get_auth_headers_at(&signed_req, TIMESTAMP, &body)
            .unwrap_err();
        assert!(matches!(err, SdkError::MissingCredential));
        Ok(())
    }

    #[test]
    fn test_default_region_fallback() -> Result<()> {
        use crate::Region;

        let client = SdkClient::builder()
            .region(Region::Shanghai)
            .endpoint("cvm.tencentcloudapi.com")
            .client_name("SDK_RUST_TEST")
            .build()?;

        // 请求未指定 region 时，回退到 SdkClient 的默认 region
        let req_without_region = SdkRequest::builder()
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .payload(DemoRequest {})
            .build();
        let headers = client.get_default_headers(
            &req_without_region,
            TIMESTAMP.as_second().to_string().as_str(),
        )?;
        assert_eq!(headers.get("X-TC-Region").unwrap(), "ap-shanghai");

        // 请求显式指定 region 时，优先使用请求级 region
        let req_with_region = SdkRequest::builder()
            .region(Region::Beijing)
            .service("cvm")
            .action("DescribeRegions")
            .version("2017-03-12")
            .payload(DemoRequest {})
            .build();
        let headers = client
            .get_default_headers(&req_with_region, TIMESTAMP.as_second().to_string().as_str())?;
        assert_eq!(headers.get("X-TC-Region").unwrap(), "ap-beijing");
        Ok(())
    }

    #[test]
    fn test_unsigned_payload_canonical_request_and_header() -> Result<()> {
        let client = SdkClient::builder()
            .maybe_region(None)
            .credential(
                Credential::builder()
                    .secret_id("AKID********************************")
                    .secret_key("********************************")
                    .build(),
            )
            .client_profile(
                crate::ClientProfile::builder()
                    .unsigned_payload(true)
                    .build(),
            )
            .client_name(get_sdk_client_name!())
            .endpoint("cvm.tencentcloudapi.com")
            .build()?;
        let request = get_request();
        let body = serde_json::to_vec(request.payload())?;
        let (canonical_request, _) =
            client.get_canonical_request_string(request.action().as_str(), &body)?;
        assert!(
            canonical_request.ends_with(&sha256_hex(b"UNSIGNED-PAYLOAD")),
            "{canonical_request}"
        );

        let headers = client.get_auth_headers_at(&request, TIMESTAMP, &body)?;
        assert_eq!(
            headers.get("X-TC-Content-SHA256").unwrap(),
            "UNSIGNED-PAYLOAD"
        );
        Ok(())
    }

    /// 签名头中的 SecretId 与 Token 必须来自同一次凭证快照。
    #[test]
    fn test_auth_headers_use_single_credential_snapshot() -> Result<()> {
        let client = SdkClient::builder()
            .credential(
                Credential::builder()
                    .secret_id("AKID-SNAPSHOT")
                    .secret_key("snapshot-secret")
                    .token("snapshot-token")
                    .build(),
            )
            .client_name(get_sdk_client_name!())
            .endpoint("cvm.tencentcloudapi.com")
            .build()?;
        let request = get_request();
        let body = serde_json::to_vec(request.payload())?;
        let headers = client.get_auth_headers_at(&request, TIMESTAMP, &body)?;
        let authorization = headers.get("Authorization").unwrap().to_str()?;
        assert!(authorization.contains("Credential=AKID-SNAPSHOT/"));
        assert_eq!(headers.get("X-TC-Token").unwrap(), "snapshot-token");

        client.set_credential(
            Credential::builder()
                .secret_id("AKID-ROTATED")
                .secret_key("rotated-secret")
                .token("rotated-token")
                .build(),
        )?;
        let headers = client.get_auth_headers_at(&request, TIMESTAMP, &body)?;
        let authorization = headers.get("Authorization").unwrap().to_str()?;
        assert!(authorization.contains("Credential=AKID-ROTATED/"));
        assert_eq!(headers.get("X-TC-Token").unwrap(), "rotated-token");
        Ok(())
    }

    #[test]
    fn expired_credential_rejected_before_sign() -> Result<()> {
        let handle = Credential::new("id", "key").into_handle();
        handle.replace_expiring(Credential::new("id", "key"), 1);
        handle.record_refresh_error("refresh failed".into());
        let client = SdkClient::builder()
            .credential_handle(handle)
            .client_name(get_sdk_client_name!())
            .endpoint("cvm.tencentcloudapi.com")
            .build()?;
        let request = get_request();
        let body = serde_json::to_vec(request.payload())?;
        let err = client
            .get_auth_headers_at(&request, TIMESTAMP, &body)
            .unwrap_err();
        match err {
            SdkError::CredentialExpired {
                expired_time,
                last_refresh_error,
            } => {
                assert_eq!(expired_time, 1);
                assert_eq!(last_refresh_error.as_deref(), Some("refresh failed"));
            }
            other => panic!("expected CredentialExpired, got {other:?}"),
        }
        Ok(())
    }
}
