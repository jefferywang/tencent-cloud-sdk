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
/// - 与 Go SDK 的 `safeURLEncode` 对应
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

/// 简化对象键名，防止路径遍历攻击
///
/// 对应 Go SDK 的 `objectKeySimplifyCheck`
/// 将路径中的 `.` 和 `..` 进行标准化处理
///
/// # Examples
/// ```
/// use cos_rs::helper::simplify_object_key;
/// assert_eq!(simplify_object_key("a/b/../c"), "a/c");
/// assert_eq!(simplify_object_key("a/./b/c"), "a/b/c");
/// assert_eq!(simplify_object_key("/a/b/../c"), "/a/c");
/// ```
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
