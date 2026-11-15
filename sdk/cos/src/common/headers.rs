//! 响应头 → 结构体
//!
//! 结构体通过 `#[derive(FromResponseHeaders)]` 自动实现 [`FromResponseHeaders`]，
//! 字段标注规则见 `tencent-cloud-cos-derive` crate 文档。
//! 本模块中的 `response_header*` 函数供宏生成的代码调用。

use std::{fmt::Display, str::FromStr};

use http::{HeaderMap, HeaderValue};

use crate::{CosError, CosResult};

pub(crate) use tencent_cloud_cos_derive::FromResponseHeaders;

/// 可从响应头构造的类型
///
/// 一般通过 `#[derive(FromResponseHeaders)]` 实现，无需手写
pub(crate) trait FromResponseHeaders: Sized {
    /// 从响应头构造
    fn from_headers(headers: &HeaderMap) -> CosResult<Self>;
}

fn invalid_header(name: &str, reason: impl Display) -> CosError {
    CosError::InvalidResponseHeader {
        name: name.to_string(),
        reason: reason.to_string(),
    }
}

/// 以 UTF-8 读取响应头的值
///
/// 不用 `HeaderValue::to_str`：它只接受可见 ASCII，而 `x-cos-meta-*` 等头部可能是 UTF-8
fn header_str<'a>(name: &str, value: &'a HeaderValue) -> CosResult<&'a str> {
    std::str::from_utf8(value.as_bytes()).map_err(|e| invalid_header(name, e))
}

/// 读取可选响应头并解析，缺失时返回 `None`
pub(crate) fn response_header_optional<T>(headers: &HeaderMap, name: &str) -> CosResult<Option<T>>
where
    T: FromStr,
    T::Err: Display,
{
    headers
        .get(name)
        .map(|value| {
            header_str(name, value)?
                .parse()
                .map_err(|e| invalid_header(name, e))
        })
        .transpose()
}

/// 读取必需响应头并解析，缺失时返回错误
///
/// 由 `FromResponseHeaders` 对非 `Option` 字段生成调用。
pub(crate) fn response_header_required<T>(headers: &HeaderMap, name: &str) -> CosResult<T>
where
    T: FromStr,
    T::Err: Display,
{
    response_header_optional(headers, name)?.ok_or_else(|| invalid_header(name, "missing"))
}

// 保持 derive 入口在 lib 编译单元中可达（生产类型字段目前多为 Option）
const _: fn(&HeaderMap, &str) -> CosResult<String> = response_header_required;

/// 收集以 `prefix` 开头的响应头，返回 `(去掉前缀的键, 值)`
pub(crate) fn response_headers_with_prefix(
    headers: &HeaderMap,
    prefix: &str,
) -> CosResult<Vec<(String, String)>> {
    headers
        .iter()
        .filter_map(|(name, value)| {
            let key = name.as_str().strip_prefix(prefix)?;
            Some(header_str(name.as_str(), value).map(|v| (key.to_string(), v.to_string())))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashMap};

    use super::*;
    use crate::Region;

    #[derive(Debug, Default, PartialEq, FromResponseHeaders)]
    struct Common {
        #[cos(header = "x-cos-request-id")]
        request_id: String,
    }

    #[derive(Debug, FromResponseHeaders)]
    struct Demo {
        #[cos(header = "x-cos-bucket-region")]
        region: Option<Region>,
        #[cos(header = "x-cos-bucket-az-type")]
        az_type: Option<String>,
        #[cos(header = "content-length")]
        size: u64,
        #[cos(header = "x-cos-forbid-overwrite")]
        forbid_overwrite: Option<bool>,
        #[cos(header_prefix = "x-cos-meta-")]
        meta: Option<BTreeMap<String, String>>,
        #[cos(header_prefix = "x-cos-tag-")]
        tags: HashMap<String, String>,
        #[cos(flatten)]
        common: Common,
        #[cos(skip)]
        ignored: String,
    }

    fn headers(pairs: &[(&'static str, &[u8])]) -> HeaderMap {
        pairs
            .iter()
            .map(|(k, v)| {
                (
                    http::HeaderName::from_static(k),
                    HeaderValue::from_bytes(v).unwrap(),
                )
            })
            .collect()
    }

    #[test]
    fn test_from_headers_all_kinds() -> CosResult<()> {
        let demo = Demo::from_headers(&headers(&[
            ("x-cos-bucket-region", b"ap-guangzhou"),
            ("x-cos-bucket-az-type", b"MAZ"),
            ("content-length", b"1024"),
            ("x-cos-forbid-overwrite", b"true"),
            ("x-cos-meta-author", "张三".as_bytes()),
            ("x-cos-meta-project", b"sdk"),
            ("x-cos-request-id", b"req-123"),
        ]))?;

        assert_eq!(demo.region, Some(Region::Guangzhou));
        assert_eq!(demo.az_type.as_deref(), Some("MAZ"));
        assert_eq!(demo.size, 1024);
        assert_eq!(demo.forbid_overwrite, Some(true));
        assert_eq!(
            demo.meta,
            Some(BTreeMap::from([
                ("author".to_string(), "张三".to_string()),
                ("project".to_string(), "sdk".to_string()),
            ]))
        );
        assert!(demo.tags.is_empty());
        assert_eq!(
            demo.common,
            Common {
                request_id: "req-123".into()
            }
        );
        assert!(demo.ignored.is_empty());
        Ok(())
    }

    /// 可选头缺失为 `None`；`Option` 的前缀 map 没有匹配项时为 `None`
    #[test]
    fn test_optional_missing() -> CosResult<()> {
        let demo = Demo::from_headers(&headers(&[
            ("content-length", b"0"),
            ("x-cos-request-id", b"req"),
        ]))?;
        assert_eq!(demo.region, None);
        assert_eq!(demo.az_type, None);
        assert_eq!(demo.forbid_overwrite, None);
        assert_eq!(demo.meta, None);
        Ok(())
    }

    #[test]
    fn test_required_missing() {
        let err = Demo::from_headers(&headers(&[("x-cos-request-id", b"req")])).unwrap_err();
        assert!(
            matches!(&err, CosError::InvalidResponseHeader { name, .. } if name == "content-length"),
            "{err}"
        );
    }

    /// flatten 结构体中的必需头缺失同样报错
    #[test]
    fn test_flatten_required_missing() {
        let err = Demo::from_headers(&headers(&[("content-length", b"0")])).unwrap_err();
        assert!(
            matches!(&err, CosError::InvalidResponseHeader { name, .. } if name == "x-cos-request-id"),
            "{err}"
        );
    }

    #[test]
    fn test_parse_error() {
        let err = Demo::from_headers(&headers(&[
            ("content-length", b"abc"),
            ("x-cos-request-id", b"req"),
        ]))
        .unwrap_err();
        assert!(
            matches!(&err, CosError::InvalidResponseHeader { name, .. } if name == "content-length"),
            "{err}"
        );
    }

    #[test]
    fn test_invalid_utf8() {
        let err = Demo::from_headers(&headers(&[
            ("content-length", b"0"),
            ("x-cos-request-id", b"req"),
            ("x-cos-meta-bad", &[0xff, 0xfe]),
        ]))
        .unwrap_err();
        assert!(
            matches!(&err, CosError::InvalidResponseHeader { name, .. } if name == "x-cos-meta-bad"),
            "{err}"
        );
    }
}
