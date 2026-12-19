use percent_encoding::{AsciiSet, NON_ALPHANUMERIC};

/// COS URL 编码的保留字符集
/// COS 签名要求：字母数字和 `-_.~` 不编码，其余全部编码
const COS_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

/// COS 专用 URL 编码
///
/// 对字符串进行百分号编码，遵循 COS 签名规范：
/// - 字母数字字符和 `-_.~` 不编码
/// - 其余字符编码为 `%XX` 格式（大写）
pub fn url_encode(s: &str) -> String {
    percent_encoding::percent_encode(s.as_bytes(), COS_ENCODE_SET).to_string()
}

/// URL 编码（保留路径中的 `/`）
///
/// 用于编码对象键名等路径参数
pub fn url_encode_path(s: &str) -> String {
    s.split('/').map(url_encode).collect::<Vec<_>>().join("/")
}

/// 解码 URL 编码的字符串
pub fn url_decode(s: &str) -> Result<String, std::string::FromUtf8Error> {
    let decoded = percent_encoding::percent_decode_str(s).collect::<Vec<u8>>();
    String::from_utf8(decoded)
}

/// 解码列举接口在 `encoding-type=url` 时返回的字段（对象键、前缀、分页标记等）
///
/// `+` 解码为空格，`%XX` 解码为对应字节。
///
/// 存储桶列举、对象版本列举、List Multipart Uploads、List Parts 在响应
/// `EncodingType` 为 `url` 时会自动调用本函数解码相关字段。
///
/// 解码结果不是合法 UTF-8 时返回 [`CosError::UrlDecode`](crate::CosError::UrlDecode)。
///
/// # 示例
///
/// ```
/// use tencent_cloud_cos::decode_uri_component;
///
/// assert_eq!(decode_uri_component("dir%2F%E8%85%BE%E8%AE%AF%E4%BA%91.jpg").unwrap(), "dir/腾讯云.jpg");
/// assert_eq!(decode_uri_component("a+b%2Bc").unwrap(), "a b+c");
/// ```
pub fn decode_uri_component(s: &str) -> crate::CosResult<String> {
    Ok(url_decode(&s.replace('+', " "))?)
}

/// 响应 `EncodingType` 是否为 `url`
pub(crate) fn is_url_encoding(encoding_type: Option<&str>) -> bool {
    encoding_type.is_some_and(|v| v.eq_ignore_ascii_case("url"))
}

/// 原地解码 URL 编码字段；空字符串保持不变
pub(crate) fn decode_url_encoded_field(value: &mut String) -> crate::CosResult<()> {
    if value.is_empty() {
        return Ok(());
    }
    *value = decode_uri_component(value)?;
    Ok(())
}

/// 原地解码可选 URL 编码字段
pub(crate) fn decode_opt_url_encoded_field(value: &mut Option<String>) -> crate::CosResult<()> {
    if let Some(v) = value.as_mut() {
        decode_url_encoded_field(v)?;
    }
    Ok(())
}

/// 简化对象键名，防止路径遍历攻击
///
/// 将路径中的 `.` 和 `..` 进行标准化处理
///
/// # 预期返回
/// - 如果路径是 `a/b/../c`，返回 `a/c`
/// - 如果路径是 `a/b/./c`，返回 `a/b/c`
/// - 如果路径是 `/a/b/../c`，返回 `/a/c`
pub fn simplify_object_key(key: &str) -> String {
    if !key.contains("/.") {
        return key.to_string();
    }

    let has_leading_slash = key.starts_with('/');
    let has_trailing_slash = key.ends_with('/');

    let parts: Vec<&str> = key.split('/').collect();
    let mut stack: Vec<&str> = Vec::new();

    for part in &parts {
        match *part {
            "." => continue,
            ".." => {
                if !stack.is_empty() {
                    stack.pop();
                }
            }
            _ => {
                stack.push(part);
            }
        }
    }

    let mut result = stack.join("/");
    if has_leading_slash && !result.starts_with('/') {
        result = format!("/{}", result);
    }
    if has_trailing_slash && !result.ends_with('/') {
        result.push('/');
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_encode() {
        assert_eq!(url_encode("hello world"), "hello%20world");
        assert_eq!(url_encode("test-file_v1.txt"), "test-file_v1.txt");
        assert_eq!(url_encode("你好"), "%E4%BD%A0%E5%A5%BD");
        assert_eq!(url_encode("a+b=c"), "a%2Bb%3Dc");
        assert_eq!(url_encode("test~value"), "test~value");
        assert_eq!(url_encode("a-b_c.d"), "a-b_c.d");
    }

    #[test]
    fn test_url_decode() {
        assert_eq!(url_decode("hello%20world").unwrap(), "hello world");
        assert_eq!(url_decode("test-file_v1.txt").unwrap(), "test-file_v1.txt");
        assert_eq!(url_decode("%E4%BD%A0%E5%A5%BD").unwrap(), "你好");
        assert_eq!(url_decode("a%2Bb%3Dc").unwrap(), "a+b=c");
        assert_eq!(url_decode("test~value").unwrap(), "test~value");
        assert_eq!(url_decode("a-b_c.d").unwrap(), "a-b_c.d");
    }

    #[test]
    fn test_decode_uri_component() {
        // 官方文档案例：腾讯云.jpg
        assert_eq!(
            decode_uri_component("%E8%85%BE%E8%AE%AF%E4%BA%91.jpg").unwrap(),
            "腾讯云.jpg"
        );
        assert_eq!(decode_uri_component("dir%2Fa%20b").unwrap(), "dir/a b");
        assert_eq!(decode_uri_component("a+b%2Bc").unwrap(), "a b+c");
        // 无需解码的字符串原样返回
        assert_eq!(
            decode_uri_component("plain-key_v1.txt").unwrap(),
            "plain-key_v1.txt"
        );
        // 格式错误的转义原样保留
        assert_eq!(decode_uri_component("100%").unwrap(), "100%");
        assert_eq!(decode_uri_component("%ZZ").unwrap(), "%ZZ");
        // 非法 UTF-8 报错
        assert!(matches!(
            decode_uri_component("%FF"),
            Err(crate::CosError::UrlDecode(_))
        ));
    }

    #[test]
    fn test_url_encode_path() {
        assert_eq!(
            url_encode_path("test/hello world.txt"),
            "test/hello%20world.txt"
        );
        assert_eq!(url_encode_path("/a/b/c"), "/a/b/c");
    }

    #[test]
    fn test_simplify_object_key() {
        assert_eq!(simplify_object_key("a/b/../c"), "a/c");
        assert_eq!(simplify_object_key("a/./b/c"), "a/b/c");
        assert_eq!(simplify_object_key("/a/b/../c"), "/a/c");
        assert_eq!(simplify_object_key("a/b/c"), "a/b/c");

        // 前导空串段被 `..` 弹出后，join 结果丢失开头 `/`，
        // 触发第 72-74 行重新补回前导斜杠：`/../a` -> `/a`
        assert_eq!(simplify_object_key("/../a"), "/a");

        // 所有非空段被 `..` 消尽、仅剩空串，join 为空，
        // 而原 key 以 `/` 结尾，触发第 75-77 行补回尾随斜杠：`a/../` -> `/`
        assert_eq!(simplify_object_key("a/../"), "/");

        // 同时带前导与尾随斜杠、结果已自带两侧 `/`（两个 if 均不进入内部），
        // 作为对照确保不会重复添加：`/a/../` -> `/`
        assert_eq!(simplify_object_key("/a/../"), "/");

        // 尾随斜杠正常保留：`a/b/../` -> `a/`
        assert_eq!(simplify_object_key("a/b/../"), "a/");
    }
}
