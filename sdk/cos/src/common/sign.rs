use std::{collections::BTreeMap, time::Duration};

use tencent_cloud_common::Credential;
use zeroize::Zeroizing;

use crate::{
    AuthTime, CosError, CosResult,
    helper::{hmac_sha1_hex, sha1_hex, url_encode, url_encode_path},
};

/// 步骤1: 计算签名密钥 (SignKey)
///
/// SignKey = HMAC-SHA1(SecretKey, KeyTime)
fn cal_sign_key(secret_key: &str, key_time: &str) -> Zeroizing<String> {
    Zeroizing::new(hmac_sha1_hex(secret_key.as_bytes(), key_time.as_bytes()))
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
pub(crate) fn is_sign_header(key: &str) -> bool {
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
/// * `uri_path` - 签名用请求路径，使用解码后的原始对象键（如 `"/object-key"`、`"/测试.jpg"`）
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

/// POST Object 表单签名（底层密码学运算）
///
/// 签名算法：
/// 1. 构建 policy JSON → Base64 编码
/// 2. SignKey = HMAC-SHA1(SecretKey, KeyTime)
/// 3. StringToSign = SHA1Hex(Policy JSON 原文)
/// 4. Signature = HMAC-SHA1(SignKey, StringToSign)
///
/// 返回 `(policy_base64, signature)` 二元组。
fn post_object_sign(secret_key: &str, key_time: &str, policy_json: &str) -> (String, String) {
    use base64::Engine;
    let policy_b64 = base64::engine::general_purpose::STANDARD.encode(policy_json.as_bytes());
    let sign_key = cal_sign_key(secret_key, key_time);
    let string_to_sign = sha1_hex(policy_json.as_bytes());
    let signature = hmac_sha1_hex(sign_key.as_bytes(), string_to_sign.as_bytes());
    (policy_b64, signature)
}

/// POST Object 鉴权结果
///
/// 包含所有需要注入到 multipart 表单的签名字段，可直接遍历 \[`fields`\] 写入表单。
///
/// 官方文档：<https://cloud.tencent.com/document/product/436/14690>
#[derive(Debug, Clone)]
pub struct PostObjectAuth {
    /// 需要写入表单的签名字段（有序），按 COS 要求的字段名和值。
    ///
    /// 包含：`policy`、`q-sign-algorithm`、`q-ak`、`q-key-time`、`q-signature`，
    /// 以及（若有临时凭证）`x-cos-security-token`。
    pub fields: Vec<(String, String)>,
}

/// 构建 POST Object 表单鉴权
///
/// 根据凭证、时间范围、业务表单字段和额外 policy 条件，自动：
/// 1. 构建 policy JSON（含 expiration 和 conditions）
/// 2. 计算签名
/// 3. 返回 [`PostObjectAuth`]，调用方只需将 `fields` 注入 multipart form
///
/// Policy 会约束 `key`；`bucket` 在能解析出桶名时一并约束。
/// `key` 含 `${filename}` 时使用 `starts-with` 前缀匹配，否则精确匹配。
///
/// # Arguments
/// * `credential` - 腾讯云凭证
/// * `auth_time` - 签名时间范围
/// * `form_fields` - 业务表单字段（由 `RequestParts::from_options` 产生）
/// * `bucket` - 存储桶名；自定义域名无法从 Host 解析时可传 `None`
/// * `key` - 对象键（可含 `${filename}`）
pub fn build_post_object_auth(
    credential: &Credential,
    auth_time: &AuthTime,
    form_fields: &BTreeMap<String, String>,
    bucket: Option<&str>,
    key: &str,
) -> CosResult<PostObjectAuth> {
    // 生成 KeyTime
    let key_time = auth_time.key_time_str();

    // 构建 expiration
    let expiration = {
        let ts = jiff::Timestamp::from_second(auth_time.sign_end_time)
            .map_err(|e| CosError::Internal(format!("invalid timestamp: {e}")))?;
        ts.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
    };

    // 构建 conditions（使用 serde_json 结构化构造，避免手工拼接导致的 JSON 注入）
    let mut conditions = vec![
        serde_json::json!({ "q-sign-algorithm": "sha1" }),
        serde_json::json!({ "q-ak": credential.secret_id() }),
        serde_json::json!({ "q-sign-time": key_time }),
    ];
    if let Some(token) = credential.token().filter(|t| !t.is_empty()) {
        conditions.push(serde_json::json!({ "x-cos-security-token": token }));
    }
    if let Some(bucket) = bucket.filter(|b| !b.is_empty()) {
        conditions.push(serde_json::json!({ "bucket": bucket }));
    }
    conditions.push(post_object_key_condition(key));
    for (name, value) in form_fields {
        let mut entry = serde_json::Map::with_capacity(1);
        entry.insert(name.clone(), serde_json::Value::String(value.clone()));
        conditions.push(serde_json::Value::Object(entry));
    }

    let policy = serde_json::json!({
        "expiration": expiration,
        "conditions": conditions,
    });
    let policy_json = serde_json::to_string(&policy)?;

    // 计算签名
    let (policy_b64, signature) =
        post_object_sign(credential.secret_key(), &key_time, &policy_json);

    // 组装签名字段
    let mut fields = vec![
        ("policy".to_string(), policy_b64),
        ("q-sign-algorithm".to_string(), "sha1".to_string()),
        ("q-ak".to_string(), credential.secret_id().to_string()),
        ("q-key-time".to_string(), key_time),
        ("q-signature".to_string(), signature),
    ];
    if let Some(token) = credential.token().filter(|t| !t.is_empty()) {
        fields.push(("x-cos-security-token".to_string(), token.to_string()));
    }

    Ok(PostObjectAuth { fields })
}

/// POST policy 的 key 条件：普通键精确匹配；`${filename}` 用 starts-with 前缀。
fn post_object_key_condition(key: &str) -> serde_json::Value {
    if let Some(idx) = key.find("${filename}") {
        serde_json::json!(["starts-with", "$key", &key[..idx]])
    } else {
        serde_json::json!({ "key": key })
    }
}

/// 预签名 URL 选项
#[derive(Debug, Clone, Default)]
pub struct PresignedURLOptions {
    /// 额外的查询参数（会参与签名计算）
    pub query: BTreeMap<String, String>,

    /// 需要签名的请求头
    pub header: BTreeMap<String, String>,

    /// 自定义签名时间范围（若为 None 则使用 expire 自动生成）
    pub auth_time: Option<AuthTime>,

    /// 是否对路径中的 `/` 进行编码（`true` 时 `/` 编码为 `%2F`）
    pub encode_delimiter: bool,
}

/// 生成预签名 URL
///
/// 将签名信息作为查询参数附加到 URL 上，允许无需 SDK 即可访问。
/// 会自动从凭证中注入 SessionToken（若存在）。
/// 查询参数值按 COS 规则 UrlEncode，例如 `q-sign-time` 中的 `;` 编码为 `%3B`。
/// `Authorization` 头仍使用未编码的签名串。
///
/// - 当 `encode_delimiter` 为 `true` 时，对象键名中的 `/` 会被编码为 `%2F`
/// - 当 `encode_delimiter` 为 `false` 时（默认），`/` 保持不变
///
/// # Arguments
/// * `credential` - 认证凭证
/// * `method` - HTTP 方法
/// * `base_url` - 基础 URL
/// * `object_key` - 对象键名
/// * `expire` - 签名有效期
/// * `opt` - 预签名选项（可选）
pub fn get_presigned_url(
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

    let trimmed = object_key.trim_start_matches('/');
    // 签名使用原始路径；最终 URL 再按 COS 规则编码。
    let sign_path = format!("/{trimmed}");
    let uri_path = if opt.encode_delimiter {
        format!("/{}", url_encode(trimmed))
    } else {
        format!("/{}", url_encode_path(trimmed))
    };

    let sign_params = opt.query.clone();
    let sign_headers = opt.header.clone();

    let sign_key = cal_sign_key(credential.secret_key(), &auth_time.key_time_str());
    let (format_headers, header_list) = gen_format_headers(&sign_headers);
    let (format_parameters, param_list) = gen_format_parameters(&sign_params);
    let format_string = gen_format_string(method, &sign_path, &format_parameters, &format_headers);
    let string_to_sign = cal_string_to_sign(&auth_time.sign_time_str(), &format_string);
    let signature = cal_signature(&sign_key, &string_to_sign);

    let mut url_params = vec![
        format!("q-sign-algorithm={}", url_encode("sha1")),
        format!("q-ak={}", url_encode(credential.secret_id())),
        format!("q-sign-time={}", url_encode(&auth_time.sign_time_str())),
        format!("q-key-time={}", url_encode(&auth_time.key_time_str())),
        format!("q-header-list={}", url_encode(&header_list)),
        format!("q-url-param-list={}", url_encode(&param_list)),
        format!("q-signature={}", url_encode(&signature)),
    ];

    if let Some(token) = credential.token()
        && !token.is_empty()
    {
        url_params.push(format!("x-cos-security-token={}", url_encode(token)));
    }

    for (k, v) in &sign_params {
        url_params.push(format!("{}={}", url_encode(k), url_encode(v)));
    }

    let base_url = base_url.trim_end_matches('/');
    format!("{}{}?{}", base_url, uri_path, url_params.join("&"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SECRET_ID: &str = "AKIDEXAMPLE";
    const TEST_SECRET_KEY: &str = "SECRETKEYEXAMPLE";

    fn test_credential() -> Credential {
        Credential::new(TEST_SECRET_ID, TEST_SECRET_KEY)
    }

    fn fixed_auth_time(start: i64, end: i64) -> AuthTime {
        AuthTime::builder()
            .sign_start_time(start)
            .sign_end_time(end)
            .key_start_time(start)
            .key_end_time(end)
            .build()
    }

    #[test]
    fn test_cal_sign_key() {
        let sign_key = cal_sign_key(TEST_SECRET_KEY, "1557989151;1557996351");
        assert_eq!(&*sign_key, "e179cbd60d493e47864bda9c0dccf63222825e3b");
    }

    /// 对齐官方「上传对象」示例：<https://cloud.tencent.com/document/product/436/7778>
    ///
    /// 官方 HttpString 含 Date。SDK 按 [`NEED_SIGN_HEADERS`] 筛选签名头，Date 不参与签名，
    /// 因此 `new_authorization` 的黄金向量按 SDK 实际签名头锁定。
    #[test]
    fn official_put_object_signature_vector() {
        let official_http_string = "put\n/exampleobject(腾讯云)\n\ncontent-length=13&content-md5=mQ%2FfVh815F3k6TAUm8m0eg%3D%3D&content-type=text%2Fplain&date=Thu%2C%2016%20May%202019%2006%3A45%3A51%20GMT&host=examplebucket-1250000000.cos.ap-beijing.myqcloud.com&x-cos-acl=private&x-cos-grant-read=uin%3D%22100000000011%22\n";
        assert_eq!(
            sha1_hex(official_http_string.as_bytes()),
            "8b2751e77f43a0995d6e9eb9477f4b685cca4172"
        );

        let mut headers = BTreeMap::new();
        headers.insert(
            "Date".to_string(),
            "Thu, 16 May 2019 06:45:51 GMT".to_string(),
        );
        headers.insert(
            "Host".to_string(),
            "examplebucket-1250000000.cos.ap-beijing.myqcloud.com".to_string(),
        );
        headers.insert("Content-Type".to_string(), "text/plain".to_string());
        headers.insert("Content-Length".to_string(), "13".to_string());
        headers.insert(
            "Content-MD5".to_string(),
            "mQ/fVh815F3k6TAUm8m0eg==".to_string(),
        );
        headers.insert("x-cos-acl".to_string(), "private".to_string());
        headers.insert(
            "x-cos-grant-read".to_string(),
            "uin=\"100000000011\"".to_string(),
        );

        let (formatted, header_list) = gen_format_headers(&headers);
        assert_eq!(
            header_list,
            "content-length;content-md5;content-type;host;x-cos-acl;x-cos-grant-read"
        );
        assert_eq!(
            formatted,
            "content-length=13&content-md5=mQ%2FfVh815F3k6TAUm8m0eg%3D%3D&content-type=text%2Fplain&host=examplebucket-1250000000.cos.ap-beijing.myqcloud.com&x-cos-acl=private&x-cos-grant-read=uin%3D%22100000000011%22"
        );

        let auth = new_authorization(
            &test_credential(),
            "PUT",
            "/exampleobject(腾讯云)",
            &headers,
            &BTreeMap::new(),
            &fixed_auth_time(1557989151, 1557996351),
        );
        assert_eq!(
            auth,
            "q-sign-algorithm=sha1&q-ak=AKIDEXAMPLE&q-sign-time=1557989151;1557996351&q-key-time=1557989151;1557996351&q-header-list=content-length;content-md5;content-type;host;x-cos-acl;x-cos-grant-read&q-url-param-list=&q-signature=1bf631974fcb4efff473ccdb8e74d378af07b510"
        );
    }

    /// 对齐官方「下载对象」示例：查询参数参与签名。
    #[test]
    fn official_get_object_signature_vector() {
        let mut headers = BTreeMap::new();
        headers.insert(
            "Date".to_string(),
            "Thu, 16 May 2019 06:55:53 GMT".to_string(),
        );
        headers.insert(
            "Host".to_string(),
            "examplebucket-1250000000.cos.ap-beijing.myqcloud.com".to_string(),
        );
        let mut params = BTreeMap::new();
        params.insert(
            "response-content-type".to_string(),
            "application/octet-stream".to_string(),
        );
        params.insert(
            "response-cache-control".to_string(),
            "max-age=600".to_string(),
        );

        let (formatted_params, param_list) = gen_format_parameters(&params);
        assert_eq!(param_list, "response-cache-control;response-content-type");
        assert_eq!(
            formatted_params,
            "response-cache-control=max-age%3D600&response-content-type=application%2Foctet-stream"
        );

        let official_http_string = "get\n/exampleobject(腾讯云)\nresponse-cache-control=max-age%3D600&response-content-type=application%2Foctet-stream\ndate=Thu%2C%2016%20May%202019%2006%3A55%3A53%20GMT&host=examplebucket-1250000000.cos.ap-beijing.myqcloud.com\n";
        assert_eq!(
            sha1_hex(official_http_string.as_bytes()),
            "54ecfe22f59d3514fdc764b87a32d8133ea611e6"
        );

        let (formatted_headers, header_list) = gen_format_headers(&headers);
        assert_eq!(header_list, "host");
        assert_eq!(
            formatted_headers,
            "host=examplebucket-1250000000.cos.ap-beijing.myqcloud.com"
        );
        assert_eq!(
            &*cal_sign_key(TEST_SECRET_KEY, "1557989753;1557996953"),
            "43228d2a1435f6061bf6f2543d65d7b87cda6519"
        );

        let auth = new_authorization(
            &test_credential(),
            "GET",
            "/exampleobject(腾讯云)",
            &headers,
            &params,
            &fixed_auth_time(1557989753, 1557996953),
        );
        assert_eq!(
            auth,
            "q-sign-algorithm=sha1&q-ak=AKIDEXAMPLE&q-sign-time=1557989753;1557996953&q-key-time=1557989753;1557996953&q-header-list=host&q-url-param-list=response-cache-control;response-content-type&q-signature=006e7c491f42ae519225434876c04672642d22d1"
        );
    }

    #[test]
    fn test_get_presigned_url_trims_trailing_slash() {
        let cred = Credential::builder()
            .secret_id("AKID_TEST")
            .secret_key("SECRET_TEST")
            .build();
        let url_without_slash = get_presigned_url(
            &cred,
            "GET",
            "https://example-1250000000.cos.ap-guangzhou.myqcloud.com",
            "dir/file.txt",
            Duration::from_secs(3600),
            None,
        );
        let url_with_slash = get_presigned_url(
            &cred,
            "GET",
            "https://example-1250000000.cos.ap-guangzhou.myqcloud.com/",
            "dir/file.txt",
            Duration::from_secs(3600),
            None,
        );
        assert!(
            url_without_slash.starts_with(
                "https://example-1250000000.cos.ap-guangzhou.myqcloud.com/dir/file.txt?"
            )
        );
        assert!(
            url_with_slash.starts_with(
                "https://example-1250000000.cos.ap-guangzhou.myqcloud.com/dir/file.txt?"
            )
        );
    }

    #[test]
    fn test_get_presigned_url_encodes_path_but_keeps_query_signature() {
        let cred = Credential::builder()
            .secret_id("AKID_TEST")
            .secret_key("SECRET_TEST")
            .build();
        let url = get_presigned_url(
            &cred,
            "GET",
            "https://example-1250000000.cos.ap-guangzhou.myqcloud.com",
            "iss13/腾讯 云.txt",
            Duration::from_secs(3600),
            None,
        );
        assert!(
            url.starts_with(
                "https://example-1250000000.cos.ap-guangzhou.myqcloud.com/iss13/%E8%85%BE%E8%AE%AF%20%E4%BA%91.txt?"
            ),
            "{url}"
        );
        assert!(url.contains("q-signature="), "{url}");
        assert!(
            url.contains("%3B"),
            "presigned query must UrlEncode ';' in q-sign-time: {url}"
        );
    }

    #[test]
    fn test_get_presigned_url_encodes_query_values() {
        let cred = Credential::builder()
            .secret_id("AKID+TEST/ID")
            .secret_key("SECRET_TEST")
            .build();
        let auth_time = AuthTime::builder()
            .sign_start_time(1557989151)
            .sign_end_time(1557996351)
            .key_start_time(1557989151)
            .key_end_time(1557996351)
            .build();
        let mut header = BTreeMap::new();
        header.insert(
            "Host".to_string(),
            "example.cos.ap-guangzhou.myqcloud.com".to_string(),
        );
        header.insert("Content-Type".to_string(), "text/plain".to_string());
        let opt = PresignedURLOptions {
            header,
            auth_time: Some(auth_time),
            ..Default::default()
        };
        let url = get_presigned_url(
            &cred,
            "GET",
            "https://example-1250000000.cos.ap-guangzhou.myqcloud.com",
            "dir/file.txt",
            Duration::from_secs(3600),
            Some(&opt),
        );

        assert!(url.contains("q-ak=AKID%2BTEST%2FID"), "{url}");
        assert!(url.contains("q-sign-time=1557989151%3B1557996351"), "{url}");
        assert!(url.contains("q-key-time=1557989151%3B1557996351"), "{url}");
        assert!(url.contains("q-header-list=content-type%3Bhost"), "{url}");
        assert!(!url.contains("q-ak=AKID+TEST/ID"), "{url}");
        assert!(!url.contains("q-sign-time=1557989151;1557996351"), "{url}");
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

        assert_eq!(
            auth,
            "q-sign-algorithm=sha1&q-ak=AKIDEXAMPLE&q-sign-time=1557989151;1557996351&q-key-time=1557989151;1557996351&q-header-list=host&q-url-param-list=&q-signature=4c3ac24590e5a892842e723a56c8d326da763aa7"
        );
    }

    #[test]
    fn session_token_does_not_change_authorization_signature() {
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
        let permanent = Credential::new("AKIDEXAMPLE", "SECRETKEYEXAMPLE");
        let temporary = Credential::builder()
            .secret_id("AKIDEXAMPLE")
            .secret_key("SECRETKEYEXAMPLE")
            .token("SESSION_TOKEN")
            .build();

        let permanent_auth = new_authorization(
            &permanent,
            "GET",
            "/",
            &headers,
            &BTreeMap::new(),
            &auth_time,
        );
        let temporary_auth = new_authorization(
            &temporary,
            "GET",
            "/",
            &headers,
            &BTreeMap::new(),
            &auth_time,
        );
        assert_eq!(permanent_auth, temporary_auth);
        assert!(!temporary_auth.contains("SESSION_TOKEN"));
        assert!(!temporary_auth.contains("x-cos-security-token"));
    }

    #[test]
    fn presigned_url_golden_signature() {
        let cred = Credential::builder()
            .secret_id("AKID+TEST/ID")
            .secret_key("SECRET_TEST")
            .build();
        let auth_time = AuthTime::builder()
            .sign_start_time(1557989151)
            .sign_end_time(1557996351)
            .key_start_time(1557989151)
            .key_end_time(1557996351)
            .build();
        let mut header = BTreeMap::new();
        header.insert(
            "Host".to_string(),
            "example.cos.ap-guangzhou.myqcloud.com".to_string(),
        );
        header.insert("Content-Type".to_string(), "text/plain".to_string());
        let opt = PresignedURLOptions {
            header,
            auth_time: Some(auth_time),
            ..Default::default()
        };
        let url = get_presigned_url(
            &cred,
            "GET",
            "https://example-1250000000.cos.ap-guangzhou.myqcloud.com",
            "dir/file.txt",
            Duration::from_secs(3600),
            Some(&opt),
        );
        assert_eq!(
            url,
            "https://example-1250000000.cos.ap-guangzhou.myqcloud.com/dir/file.txt?q-sign-algorithm=sha1&q-ak=AKID%2BTEST%2FID&q-sign-time=1557989151%3B1557996351&q-key-time=1557989151%3B1557996351&q-header-list=content-type%3Bhost&q-url-param-list=&q-signature=3950f86062ed658babaabc09e85ea64d396b43a1"
        );
    }

    #[test]
    fn test_gen_format_string() {
        let result = gen_format_string("get", "/testfile", "max-keys=100", "host=example.com");
        assert_eq!(result, "get\n/testfile\nmax-keys=100\nhost=example.com\n");
    }

    #[test]
    fn test_build_post_object_auth_escapes_json_special_chars() {
        use base64::Engine;

        let credential = Credential::builder()
            .secret_id("AKID\"inject\\id")
            .secret_key("SECRETKEYEXAMPLE")
            .token("tok\"en\\with\nnewline")
            .build();
        let auth_time = AuthTime::builder()
            .sign_start_time(1557989151)
            .sign_end_time(1557996351)
            .key_start_time(1557989151)
            .key_end_time(1557996351)
            .build();
        let form_fields = BTreeMap::from([(
            "x-cos-meta-\"bad\\key".to_string(),
            "val\"one\\}\n".to_string(),
        )]);

        let auth = build_post_object_auth(
            &credential,
            &auth_time,
            &form_fields,
            Some("examplebucket-1250000000"),
            "dir/file.txt",
        )
        .unwrap();
        let policy_b64 = auth
            .fields
            .iter()
            .find(|(k, _)| k == "policy")
            .map(|(_, v)| v.as_str())
            .unwrap();
        let policy_bytes = base64::engine::general_purpose::STANDARD
            .decode(policy_b64)
            .unwrap();
        let policy: serde_json::Value = serde_json::from_slice(&policy_bytes).unwrap();

        let conditions = policy["conditions"].as_array().unwrap();
        assert!(conditions.contains(&serde_json::json!({ "q-ak": "AKID\"inject\\id" })));
        assert!(conditions.contains(&serde_json::json!({
            "x-cos-security-token": "tok\"en\\with\nnewline"
        })));
        assert!(conditions.contains(&serde_json::json!({
            "x-cos-meta-\"bad\\key": "val\"one\\}\n"
        })));
        assert!(conditions.contains(&serde_json::json!({
            "bucket": "examplebucket-1250000000"
        })));
        assert!(conditions.contains(&serde_json::json!({ "key": "dir/file.txt" })));
    }

    fn decode_post_policy(auth: &PostObjectAuth) -> serde_json::Value {
        use base64::Engine;
        let policy_b64 = auth
            .fields
            .iter()
            .find(|(k, _)| k == "policy")
            .map(|(_, v)| v.as_str())
            .unwrap();
        let policy_bytes = base64::engine::general_purpose::STANDARD
            .decode(policy_b64)
            .unwrap();
        serde_json::from_slice(&policy_bytes).unwrap()
    }

    #[test]
    fn test_build_post_object_auth_filename_placeholder_uses_starts_with() {
        let credential = Credential::new("AKIDEXAMPLE", "SECRETKEYEXAMPLE");
        let auth_time = AuthTime::builder()
            .sign_start_time(1557989151)
            .sign_end_time(1557996351)
            .key_start_time(1557989151)
            .key_end_time(1557996351)
            .build();
        let auth = build_post_object_auth(
            &credential,
            &auth_time,
            &BTreeMap::new(),
            Some("examplebucket-1250000000"),
            "uploads/${filename}",
        )
        .unwrap();
        let policy = decode_post_policy(&auth);
        let conditions = policy["conditions"].as_array().unwrap();
        assert!(conditions.contains(&serde_json::json!(["starts-with", "$key", "uploads/"])));
        assert!(!conditions.iter().any(|c| c.get("key").is_some()));
    }

    #[test]
    fn test_build_post_object_auth_omits_bucket_when_unknown() {
        let credential = Credential::new("AKIDEXAMPLE", "SECRETKEYEXAMPLE");
        let auth_time = AuthTime::builder()
            .sign_start_time(1557989151)
            .sign_end_time(1557996351)
            .key_start_time(1557989151)
            .key_end_time(1557996351)
            .build();
        let auth = build_post_object_auth(&credential, &auth_time, &BTreeMap::new(), None, "a.txt")
            .unwrap();
        let policy = decode_post_policy(&auth);
        let conditions = policy["conditions"].as_array().unwrap();
        assert!(conditions.contains(&serde_json::json!({ "key": "a.txt" })));
        assert!(!conditions.iter().any(|c| c.get("bucket").is_some()));
    }
}
