use std::{collections::BTreeMap, time::Duration};

use tencent_cloud_common::Credential;

use crate::{
    AuthTime,
    helper::{hmac_sha1_hex, sha1_hex, url_encode, url_encode_path},
};

/// 步骤1: 计算签名密钥 (SignKey)
///
/// SignKey = HMAC-SHA1(SecretKey, KeyTime)
fn cal_sign_key(secret_key: &str, key_time: &str) -> String {
    hmac_sha1_hex(secret_key.as_bytes(), key_time.as_bytes())
}

/// 需要参与签名的 HTTP 头部（小写）
///
/// 注意：`x-cos-*` 和 `x-ci-*` 前缀的头部已通过 `is_sign_header()` 中的前缀匹配自动覆盖，
/// 此处仅列出不以这些前缀开头的需签名头部。
const NEED_SIGN_HEADERS: &[&str] = &[
    "cache-control",
    "content-disposition",
    "content-encoding",
    "content-length",
    "content-md5",
    "content-type",
    "expect",
    "expires",
    "host",
    "if-match",
    "if-modified-since",
    "if-none-match",
    "if-unmodified-since",
    "origin",
    "range",
    "transfer-encoding",
    "pic-operations",
    "access-control-request-method",
    "access-control-request-headers",
];

/// 判断 header 是否需要参与签名
fn is_sign_header(key: &str) -> bool {
    let lower = key.to_lowercase();
    lower.starts_with("x-cos-")
        || lower.starts_with("x-ci-")
        || NEED_SIGN_HEADERS.contains(&lower.as_str())
}

/// 步骤2: 格式化 Headers
///
/// 对参与签名的 headers 进行排序和编码
/// 返回 (formatted_headers, header_list)
fn gen_format_headers(headers: &BTreeMap<String, String>) -> (String, String) {
    let mut signed_headers: BTreeMap<String, String> = BTreeMap::new();

    for (key, value) in headers {
        let lower_key = key.to_lowercase();
        if is_sign_header(&lower_key) {
            signed_headers.insert(url_encode(&lower_key), url_encode(value));
        }
    }

    let header_list: Vec<String> = signed_headers.keys().cloned().collect();
    let formatted: Vec<String> = signed_headers
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect();

    (formatted.join("&"), header_list.join(";"))
}

/// 步骤2: 格式化 URL 参数
///
/// 对查询参数进行排序和编码
/// 返回 (formatted_parameters, parameter_list)
fn gen_format_parameters(params: &BTreeMap<String, String>) -> (String, String) {
    let mut encoded: BTreeMap<String, String> = BTreeMap::new();

    for (key, value) in params {
        let lower_key = key.to_lowercase();
        encoded.insert(url_encode(&lower_key), url_encode(value));
    }

    let param_list: Vec<String> = encoded.keys().cloned().collect();
    let formatted: Vec<String> = encoded
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect();

    (formatted.join("&"), param_list.join(";"))
}

/// 步骤3: 生成 FormatString
///
/// FormatString = "{http_method}\n{uri_path}\n{format_parameters}\n{format_headers}\n"
fn gen_format_string(
    method: &str,
    uri_path: &str,
    format_parameters: &str,
    format_headers: &str,
) -> String {
    format!(
        "{}\n{}\n{}\n{}\n",
        method.to_lowercase(),
        uri_path,
        format_parameters,
        format_headers
    )
}

/// 步骤4: 计算 StringToSign
///
/// StringToSign = "sha1\n{sign_time}\n{sha1(FormatString)}\n"
fn cal_string_to_sign(sign_time: &str, format_string: &str) -> String {
    format!(
        "sha1\n{}\n{}\n",
        sign_time,
        sha1_hex(format_string.as_bytes())
    )
}

/// 步骤5: 计算签名
///
/// Signature = HMAC-SHA1(SignKey, StringToSign)
fn cal_signature(sign_key: &str, string_to_sign: &str) -> String {
    hmac_sha1_hex(sign_key.as_bytes(), string_to_sign.as_bytes())
}

/// 生成完整的 Authorization 字符串
///
/// 格式：q-sign-algorithm=sha1&q-ak={SecretID}&q-sign-time={SignTime}&q-key-time={KeyTime}
///       &q-header-list={HeaderList}&q-url-param-list={ParamList}&q-signature={Signature}
fn gen_authorization(
    secret_id: &str,
    sign_time: &str,
    key_time: &str,
    header_list: &str,
    param_list: &str,
    signature: &str,
) -> String {
    format!(
        "q-sign-algorithm=sha1&q-ak={}&q-sign-time={}&q-key-time={}&q-header-list={}&q-url-param-list={}&q-signature={}",
        secret_id, sign_time, key_time, header_list, param_list, signature
    )
}

/// 生成 COS 请求的 Authorization
///
/// 这是签名的主入口函数
///
/// # Arguments
/// * `credential` - 认证凭证
/// * `method` - HTTP 方法（GET, PUT, POST 等）
/// * `uri_path` - 请求路径（如 "/object-key"）
/// * `headers` - 请求头部
/// * `params` - URL 查询参数
/// * `auth_time` - 签名时间范围
pub fn new_authorization(
    credential: &Credential,
    method: &str,
    uri_path: &str,
    headers: &BTreeMap<String, String>,
    params: &BTreeMap<String, String>,
    auth_time: &AuthTime,
) -> String {
    // Step 1: 计算 SignKey
    let sign_key = cal_sign_key(credential.secret_key(), &auth_time.key_time_str());

    // Step 2: 格式化 Headers 和 Parameters
    let (format_headers, header_list) = gen_format_headers(headers);
    let (format_parameters, param_list) = gen_format_parameters(params);

    // Step 3: 生成 FormatString
    let format_string = gen_format_string(method, uri_path, &format_parameters, &format_headers);

    // Step 4: 计算 StringToSign
    let string_to_sign = cal_string_to_sign(&auth_time.sign_time_str(), &format_string);

    // Step 5: 计算 Signature
    let signature = cal_signature(&sign_key, &string_to_sign);

    // Step 6: 生成 Authorization
    gen_authorization(
        credential.secret_id(),
        &auth_time.sign_time_str(),
        &auth_time.key_time_str(),
        &header_list,
        &param_list,
        &signature,
    )
}

/// 生成预签名 URL
///
/// 将签名信息作为查询参数附加到 URL 上，允许无需 SDK 即可访问
///
/// # Arguments
/// * `credential` - 认证凭证
/// * `method` - HTTP 方法
/// * `base_url` - 基础 URL（如 "<https://bucket-1250000000.cos.ap-guangzhou.myqcloud.com>"）
/// * `object_key` - 对象键名
/// * `params` - 额外的查询参数
/// * `headers` - 需要签名的头部
/// * `expire` - 签名有效期
pub fn get_presigned_url(
    credential: &Credential,
    method: &str,
    base_url: &str,
    object_key: &str,
    params: &BTreeMap<String, String>,
    headers: &BTreeMap<String, String>,
    expire: Duration,
) -> String {
    let auth_time = AuthTime::new(expire);
    let uri_path = format!("/{}", url_encode_path(object_key.trim_start_matches('/')));

    // 计算签名（针对空 headers，因为预签名 URL 不需要签名 header）
    let sign_key = cal_sign_key(credential.secret_key(), &auth_time.key_time_str());
    let (format_headers, header_list) = gen_format_headers(headers);
    let (format_parameters, param_list) = gen_format_parameters(params);
    let format_string = gen_format_string(method, &uri_path, &format_parameters, &format_headers);
    let string_to_sign = cal_string_to_sign(&auth_time.sign_time_str(), &format_string);
    let signature = cal_signature(&sign_key, &string_to_sign);

    // 构建 URL
    let mut url_params = vec![
        "q-sign-algorithm=sha1".to_string(),
        format!("q-ak={}", credential.secret_id()),
        format!("q-sign-time={}", auth_time.sign_time_str()),
        format!("q-key-time={}", auth_time.key_time_str()),
        format!("q-header-list={}", header_list),
        format!("q-url-param-list={}", param_list),
        format!("q-signature={}", signature),
    ];

    // 添加临时密钥的 token
    if let Some(token) = credential.token() {
        url_params.push(format!("x-cos-security-token={}", url_encode(token)));
    }

    // 添加用户自定义参数
    for (k, v) in params {
        url_params.push(format!("{}={}", url_encode(k), url_encode(v)));
    }

    format!("{}{}?{}", base_url, uri_path, url_params.join("&"))
}

/// 预签名 URL 的高级选项
#[derive(Debug, Clone, Default)]
pub struct PresignedURLOptions {
    /// 额外的查询参数（会参与签名计算）
    pub query: BTreeMap<String, String>,
    /// 需要签名的请求头
    pub header: BTreeMap<String, String>,
    /// 是否将 header 也合并到签名的 query 参数中（默认 false）
    pub sign_merged: bool,
    /// 自定义签名时间范围（若为 None 则使用 expire 自动生成）
    pub auth_time: Option<AuthTime>,
    /// 是否对路径中的 `/` 进行编码（`true` 时 `/` 编码为 `%2F`）
    pub encode_delimiter: bool,
}

/// 生成预签名 URL（V2 版本）
///
/// 相比 V1 版本增加了：
/// - 自动从凭证中获取 SessionToken 并注入到 URL 查询参数中
/// - 支持通过 `PresignedURLOptions` 自定义签名参数
///
/// # Arguments
/// * `credential` - 认证凭证（会自动注入 SessionToken）
/// * `method` - HTTP 方法
/// * `base_url` - 基础 URL
/// * `object_key` - 对象键名
/// * `expire` - 签名有效期
/// * `opt` - 预签名选项（可选）
pub fn get_presigned_url_v2(
    credential: &Credential,
    method: &str,
    base_url: &str,
    object_key: &str,
    expire: Duration,
    opt: Option<&PresignedURLOptions>,
) -> String {
    let default_opt = PresignedURLOptions::default();
    let opt = opt.unwrap_or(&default_opt);

    let auth_time = opt
        .auth_time
        .clone()
        .unwrap_or_else(|| AuthTime::new(expire));

    let uri_path = format!("/{}", url_encode_path(object_key.trim_start_matches('/')));

    // 合并用户自定义参数
    let sign_params = opt.query.clone();
    let sign_headers = opt.header.clone();

    // 计算签名
    let sign_key = cal_sign_key(credential.secret_key(), &auth_time.key_time_str());
    let (format_headers, header_list) = gen_format_headers(&sign_headers);
    let (format_parameters, param_list) = gen_format_parameters(&sign_params);
    let format_string = gen_format_string(method, &uri_path, &format_parameters, &format_headers);
    let string_to_sign = cal_string_to_sign(&auth_time.sign_time_str(), &format_string);
    let signature = cal_signature(&sign_key, &string_to_sign);

    // 构建 URL 参数
    let mut url_params = vec![
        "q-sign-algorithm=sha1".to_string(),
        format!("q-ak={}", credential.secret_id()),
        format!("q-sign-time={}", auth_time.sign_time_str()),
        format!("q-key-time={}", auth_time.key_time_str()),
        format!("q-header-list={}", header_list),
        format!("q-url-param-list={}", param_list),
        format!("q-signature={}", signature),
    ];

    // 自动注入 SessionToken（V2 增强）
    if let Some(token) = credential.token()
        && !token.is_empty()
    {
        url_params.push(format!("x-cos-security-token={}", url_encode(token)));
    }

    // 添加用户自定义参数
    for (k, v) in &sign_params {
        url_params.push(format!("{}={}", url_encode(k), url_encode(v)));
    }

    format!("{}{}?{}", base_url, uri_path, url_params.join("&"))
}

/// 生成预签名 URL（V3 版本）
///
/// 在 V2 基础上增加了 `encode_delimiter` 控制：
/// - 当 `encode_delimiter` 为 `true` 时，对象键名中的 `/` 会被编码为 `%2F`
/// - 当 `encode_delimiter` 为 `false` 时（默认），`/` 保持不变
///
/// # Arguments
/// * `credential` - 认证凭证
/// * `method` - HTTP 方法
/// * `base_url` - 基础 URL
/// * `object_key` - 对象键名
/// * `expire` - 签名有效期
/// * `opt` - 预签名选项（可选，其中 `encode_delimiter` 字段控制路径编码行为）
pub fn get_presigned_url_v3(
    credential: &Credential,
    method: &str,
    base_url: &str,
    object_key: &str,
    expire: Duration,
    opt: Option<&PresignedURLOptions>,
) -> String {
    let default_opt = PresignedURLOptions::default();
    let opt = opt.unwrap_or(&default_opt);

    let auth_time = opt
        .auth_time
        .clone()
        .unwrap_or_else(|| AuthTime::new(expire));

    // V3 增强：encode_delimiter 控制 `/` 是否编码
    let trimmed = object_key.trim_start_matches('/');
    let uri_path = if opt.encode_delimiter {
        format!("/{}", url_encode(trimmed))
    } else {
        format!("/{}", url_encode_path(trimmed))
    };

    // 合并用户自定义参数
    let sign_params = opt.query.clone();
    let sign_headers = opt.header.clone();

    // 计算签名
    let sign_key = cal_sign_key(credential.secret_key(), &auth_time.key_time_str());
    let (format_headers, header_list) = gen_format_headers(&sign_headers);
    let (format_parameters, param_list) = gen_format_parameters(&sign_params);
    let format_string = gen_format_string(method, &uri_path, &format_parameters, &format_headers);
    let string_to_sign = cal_string_to_sign(&auth_time.sign_time_str(), &format_string);
    let signature = cal_signature(&sign_key, &string_to_sign);

    // 构建 URL 参数
    let mut url_params = vec![
        "q-sign-algorithm=sha1".to_string(),
        format!("q-ak={}", credential.secret_id()),
        format!("q-sign-time={}", auth_time.sign_time_str()),
        format!("q-key-time={}", auth_time.key_time_str()),
        format!("q-header-list={}", header_list),
        format!("q-url-param-list={}", param_list),
        format!("q-signature={}", signature),
    ];

    // 自动注入 SessionToken
    if let Some(token) = credential.token()
        && !token.is_empty()
    {
        url_params.push(format!("x-cos-security-token={}", url_encode(token)));
    }

    // 添加用户自定义参数
    for (k, v) in &sign_params {
        url_params.push(format!("{}={}", url_encode(k), url_encode(v)));
    }

    format!("{}{}?{}", base_url, uri_path, url_params.join("&"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cal_sign_key() {
        let sign_key = cal_sign_key("test_secret_key", "1557989151;1557996351");
        assert!(!sign_key.is_empty());
        assert_eq!(sign_key.len(), 40);
    }

    #[test]
    fn test_gen_format_headers() {
        let mut headers = BTreeMap::new();
        headers.insert(
            "Host".to_string(),
            "example.cos.ap-guangzhou.myqcloud.com".to_string(),
        );
        headers.insert("Content-Type".to_string(), "application/xml".to_string());
        headers.insert("X-Custom-Header".to_string(), "value".to_string()); // 不应参与签名

        let (formatted, header_list) = gen_format_headers(&headers);
        assert!(formatted.contains("host="));
        assert!(formatted.contains("content-type="));
        assert!(header_list.contains("host"));
        assert!(header_list.contains("content-type"));
        // 自定义非 x-cos- 开头的 header 不参与签名
        assert!(!header_list.contains("x-custom-header"));
    }

    #[test]
    fn test_gen_format_parameters() {
        let mut params = BTreeMap::new();
        params.insert("prefix".to_string(), "test/".to_string());
        params.insert("max-keys".to_string(), "100".to_string());

        let (formatted, param_list) = gen_format_parameters(&params);
        assert!(formatted.contains("prefix="));
        assert!(formatted.contains("max-keys="));
        assert!(param_list.contains("prefix"));
        assert!(param_list.contains("max-keys"));
    }

    #[test]
    fn test_new_authorization() {
        let credential = Credential::new("AKIDEXAMPLE", "SECRETKEYEXAMPLE");
        let auth_time = AuthTime::builder()
            .sign_start_time(1557989151)
            .sign_end_time(1557996351)
            .key_start_time(1557989151)
            .key_end_time(1557996351)
            .build();

        let mut headers = BTreeMap::new();
        headers.insert(
            "host".to_string(),
            "example.cos.ap-guangzhou.myqcloud.com".to_string(),
        );

        let params = BTreeMap::new();

        let auth = new_authorization(&credential, "GET", "/", &headers, &params, &auth_time);

        assert!(auth.starts_with("q-sign-algorithm=sha1"));
        assert!(auth.contains("q-ak=AKIDEXAMPLE"));
        assert!(auth.contains("q-sign-time=1557989151;1557996351"));
        assert!(auth.contains("q-key-time=1557989151;1557996351"));
        assert!(auth.contains("q-header-list="));
        assert!(auth.contains("q-url-param-list="));
        assert!(auth.contains("q-signature="));
    }

    #[test]
    fn test_gen_format_string() {
        let result = gen_format_string("get", "/testfile", "max-keys=100", "host=example.com");
        assert_eq!(result, "get\n/testfile\nmax-keys=100\nhost=example.com\n");
    }
}
