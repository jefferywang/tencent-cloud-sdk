//! 请求选项 → 请求组成部分（请求头 / 查询参数 / 请求体）
//!
//! 选项结构体通过 `#[derive(CosOptions)]` 自动实现 [`RequestOptions`]，
//! 字段标注规则见 `tencent-cloud-cos-derive` crate 文档。

use std::{collections::BTreeMap, fmt::Display};

use bytes::Bytes;
use http::{HeaderMap, HeaderName, HeaderValue, header::CONTENT_TYPE};
use serde::Serialize;

use crate::{CosError, CosResult, helper::header_value};

pub(crate) use tencent_cloud_cos_derive::CosOptions;

/// 可写入请求的选项
///
/// 一般通过 `#[derive(CosOptions)]` 实现，无需手写
pub(crate) trait RequestOptions {
    /// 将选项写入请求组成部分
    fn apply(&self, parts: &mut RequestParts) -> CosResult<()>;
}

/// 请求组成部分
#[derive(Debug, Default)]
pub(crate) struct RequestParts {
    pub(crate) headers: HeaderMap,
    pub(crate) query: BTreeMap<String, String>,
    pub(crate) body: Option<Bytes>,
    pub(crate) form: BTreeMap<String, String>,
}

impl RequestParts {
    /// 由可选的选项构造；`None` 时返回空的请求组成部分
    pub(crate) fn from_options<T: RequestOptions>(opt: Option<&T>) -> CosResult<Self> {
        let mut parts = Self::default();
        if let Some(opt) = opt {
            opt.apply(&mut parts)?;
        }
        Ok(parts)
    }

    /// 写入请求头
    ///
    /// `name` 由宏在编译期校验过（小写的合法 HTTP token），`from_static` 不会 panic
    pub(crate) fn insert_header(
        &mut self,
        name: &'static str,
        value: &impl Display,
    ) -> CosResult<()> {
        self.headers.insert(
            HeaderName::from_static(name),
            header_value(&value.to_string())?,
        );
        Ok(())
    }

    /// 写入 `{prefix}{key}` 请求头，用于 `x-cos-meta-*` 等自定义头部
    pub(crate) fn insert_prefixed_header(
        &mut self,
        prefix: &str,
        key: &impl Display,
        value: &impl Display,
    ) -> CosResult<()> {
        let name = format!("{prefix}{key}");
        let name = HeaderName::from_bytes(name.as_bytes())
            .map_err(|e| CosError::InvalidConfig(format!("invalid header name '{name}': {e}")))?;
        self.headers.insert(name, header_value(&value.to_string())?);
        Ok(())
    }

    /// 写入查询参数
    pub(crate) fn insert_query(&mut self, name: &str, value: &(impl Display + ?Sized)) {
        self.query.insert(name.to_string(), value.to_string());
    }

    /// 写入表单字段（用于 POST Object 等 multipart 请求）
    pub(crate) fn insert_form(&mut self, name: &str, value: &impl Display) {
        self.form.insert(name.to_string(), value.to_string());
    }

    /// 写入 `{prefix}{key}` 表单字段，用于 `x-cos-meta-*` 等自定义元数据
    pub(crate) fn insert_prefixed_form(
        &mut self,
        prefix: &str,
        key: &impl Display,
        value: &impl Display,
    ) {
        self.form
            .insert(format!("{prefix}{key}"), value.to_string());
    }

    /// 序列化为 XML 作为请求体，并设置 `Content-Type: application/xml`
    pub(crate) fn set_xml_body(&mut self, value: &impl Serialize) -> CosResult<()> {
        let xml = quick_xml::se::to_string(value)?;
        self.set_body(Bytes::from(xml))?;
        self.headers
            .insert(CONTENT_TYPE, HeaderValue::from_static("application/xml"));
        Ok(())
    }

    /// 序列化为 JSON 作为请求体，并设置 `Content-Type: application/json`
    pub(crate) fn set_json_body(&mut self, value: &impl Serialize) -> CosResult<()> {
        let json = serde_json::to_vec(value)?;
        self.set_body(Bytes::from(json))?;
        self.headers
            .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        Ok(())
    }

    /// 直接作为请求体
    ///
    /// 由 `CosOptions` 对 `#[cos(body = "raw")]` 生成调用；当前生产类型未使用该标注，
    /// 仅单测覆盖，故保留 `allow` 避免 lib 编译告警。
    #[allow(dead_code)]
    pub(crate) fn set_raw_body(&mut self, value: impl Into<Bytes>) -> CosResult<()> {
        self.set_body(value.into())
    }

    /// 请求体只能设置一次（`flatten` 嵌套时可能在运行时重复设置）
    fn set_body(&mut self, body: Bytes) -> CosResult<()> {
        if self.body.is_some() {
            return Err(CosError::Internal(
                "request body is set more than once".into(),
            ));
        }
        self.body = Some(body);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize)]
    struct Config {
        #[serde(rename = "Name")]
        name: &'static str,
    }

    #[derive(CosOptions)]
    struct Inner {
        #[cos(header = "x-cos-acl")]
        acl: Option<String>,
        #[cos(query = "inner")]
        inner: Option<u32>,
    }

    #[derive(CosOptions)]
    struct Demo {
        #[cos(header = "x-cos-tagging")]
        tagging: Option<String>,
        #[cos(header = "x-cos-forbid-overwrite")]
        forbid_overwrite: bool,
        #[cos(header_prefix = "x-cos-meta-")]
        meta: Option<BTreeMap<String, String>>,
        #[cos(query = "max-keys")]
        max_keys: Option<u32>,
        #[cos(query = "marker")]
        marker: Option<String>,
        #[cos(body = "xml")]
        config: Option<Config>,
        #[cos(flatten)]
        inner: Option<Inner>,
        #[cos(skip)]
        #[allow(dead_code)]
        ignored: String,
    }

    #[derive(CosOptions)]
    struct RawBody {
        #[cos(body = "raw")]
        data: Bytes,
    }

    #[derive(CosOptions)]
    struct TwoBodies {
        #[cos(body = "xml")]
        config: Config,
        #[cos(flatten)]
        raw: RawBody,
    }

    fn full_demo() -> Demo {
        Demo {
            tagging: Some("k1=v1&k2=v2".into()),
            forbid_overwrite: true,
            meta: Some(BTreeMap::from([("author".into(), "jeffery".into())])),
            max_keys: Some(10),
            marker: None,
            config: Some(Config { name: "demo" }),
            inner: Some(Inner {
                acl: Some("private".into()),
                inner: Some(1),
            }),
            ignored: "ignored".into(),
        }
    }

    #[test]
    fn test_apply_all_locations() -> CosResult<()> {
        let parts = RequestParts::from_options(Some(&full_demo()))?;

        assert_eq!(parts.headers.len(), 5);
        assert_eq!(parts.headers["x-cos-tagging"], "k1=v1&k2=v2");
        assert_eq!(parts.headers["x-cos-forbid-overwrite"], "true");
        assert_eq!(parts.headers["x-cos-meta-author"], "jeffery");
        assert_eq!(parts.headers["x-cos-acl"], "private");
        assert_eq!(parts.headers[CONTENT_TYPE], "application/xml");

        assert_eq!(
            parts.query,
            BTreeMap::from([
                ("inner".to_string(), "1".to_string()),
                ("max-keys".to_string(), "10".to_string()),
            ])
        );

        assert_eq!(
            parts.body.as_deref(),
            Some(b"<Config><Name>demo</Name></Config>".as_slice())
        );
        Ok(())
    }

    /// `None` 字段不写入；非 `Option` 字段总是写入
    #[test]
    fn test_none_fields_skipped() -> CosResult<()> {
        let demo = Demo {
            tagging: None,
            forbid_overwrite: false,
            meta: None,
            max_keys: None,
            marker: None,
            config: None,
            inner: None,
            ignored: String::new(),
        };
        let parts = RequestParts::from_options(Some(&demo))?;
        assert_eq!(parts.headers.len(), 1);
        assert_eq!(parts.headers["x-cos-forbid-overwrite"], "false");
        assert!(parts.query.is_empty());
        assert!(parts.body.is_none());
        Ok(())
    }

    #[test]
    fn test_from_options_none() -> CosResult<()> {
        let parts = RequestParts::from_options::<Demo>(None)?;
        assert!(parts.headers.is_empty());
        assert!(parts.query.is_empty());
        assert!(parts.body.is_none());
        Ok(())
    }

    #[test]
    fn test_raw_body() -> CosResult<()> {
        let parts = RequestParts::from_options(Some(&RawBody {
            data: Bytes::from_static(b"hello"),
        }))?;
        assert_eq!(parts.body.as_deref(), Some(b"hello".as_slice()));
        assert!(parts.headers.is_empty());
        Ok(())
    }

    /// 通过 `flatten` 嵌套导致请求体被设置两次时，运行时报错
    #[test]
    fn test_body_set_twice_via_flatten() {
        let opt = TwoBodies {
            config: Config { name: "demo" },
            raw: RawBody {
                data: Bytes::from_static(b"hello"),
            },
        };
        let err = RequestParts::from_options(Some(&opt)).unwrap_err();
        assert!(matches!(err, CosError::Internal(_)));
    }

    #[test]
    fn test_invalid_header_value() {
        let mut demo = full_demo();
        demo.tagging = Some("bad\nvalue".into());
        let err = RequestParts::from_options(Some(&demo)).unwrap_err();
        assert!(matches!(err, CosError::InvalidConfig(_)));
    }

    #[test]
    fn test_invalid_prefixed_header_name() {
        let mut demo = full_demo();
        demo.meta = Some(BTreeMap::from([("bad key".into(), "v".into())]));
        let err = RequestParts::from_options(Some(&demo)).unwrap_err();
        assert!(matches!(err, CosError::InvalidConfig(_)));
    }
}
