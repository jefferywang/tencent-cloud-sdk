//! Tencent Cloud COS SDK 的过程宏
//!
//! 默认在 `tencent-cloud-cos` 内部生成 `crate::` 路径，在外部 crate 中生成
//! `::tencent_cloud_cos::` 路径，也支持通过容器属性 `#[cos(crate = "path::to::cos")]` 显式覆盖。
//! 每个字段都必须有且仅有一个 `#[cos(...)]` 标注，防止新增字段时遗漏。
//!
//! # `#[derive(CosOptions)]`：请求选项 → 请求
//!
//! 实现 `crate::RequestOptions`，把选项结构体写入请求头 / 查询参数 / 请求体。
//!
//! | 标注 | 含义 |
//! |---|---|
//! | `#[cos(header = "x-cos-acl")]` | 写入请求头，名称必须为小写的合法 HTTP token |
//! | `#[cos(header_prefix = "x-cos-meta-")]` | 字段为 map，每个键值对写入 `{prefix}{key}` 请求头 |
//! | `#[cos(query = "max-keys")]` | 写入查询参数 |
//! | `#[cos(form = "Cache-Control")]` | 写入表单字段（用于 POST Object 等 multipart 请求），名称保留原始大小写 |
//! | `#[cos(form_prefix = "x-cos-meta-")]` | 字段为 map，每个键值对写入 `{prefix}{key}` 表单字段 |
//! | `#[cos(body = "xml")]` | 序列化为 XML 作为请求体，并设置 `Content-Type: application/xml` |
//! | `#[cos(body = "raw")]` | 字段值（`Into<Bytes>`）直接作为请求体 |
//! | `#[cos(flatten)]` | 字段类型同样实现了 `RequestOptions`，展开写入 |
//! | `#[cos(skip)]` | 不参与请求构造 |
//!
//! - `Option<T>` 字段为 `None` 时跳过，其他类型的字段总是写入
//! - 请求头 / 查询参数的值通过 `Display` 转换为字符串
//!
//! # `#[derive(FromResponseHeaders)]`：响应头 → 结构体
//!
//! 实现 `crate::FromResponseHeaders`，从响应头中取值构造结构体。
//!
//! | 标注 | 含义 |
//! |---|---|
//! | `#[cos(header = "x-cos-bucket-region")]` | 读取该响应头，通过 `FromStr` 解析为字段类型 |
//! | `#[cos(header_prefix = "x-cos-meta-")]` | 收集所有以该前缀开头的响应头，键为去掉前缀后的部分，字段为 map |
//! | `#[cos(flatten)]` | 字段类型同样实现了 `FromResponseHeaders`，从同一组响应头中解析 |
//! | `#[cos(skip)]` | 不从响应头读取，使用 `Default::default()` |
//!
//! - `Option<T>` 字段：响应头缺失时为 `None`；`header_prefix` 没有匹配项时为 `None`
//! - 非 `Option` 字段：`header` 缺失时返回错误；`header_prefix` 没有匹配项时为空 map
//! - 不支持 `query`、`body`；`flatten` 字段不能是 `Option`
//!
//! # `#[derive(FromHttpResponse)]`：完整 HTTP 响应 → 结构体
//!
//! 实现 `crate::FromHttpResponse`。在结构体上用容器标注指定解析方式：
//!
//! | 标注 | 含义 |
//! |---|---|
//! | `#[cos(from_http = "xml")]` | 从响应 body 反序列化 XML（`quick_xml`） |
//! | `#[cos(from_http = "json")]` | 从响应 body 反序列化 JSON（`serde_json`） |
//! | `#[cos(from_http = "headers")]` | 委托给 [`FromResponseHeaders`]（需同时 derive 或手写实现） |
//!
//! 需要结合 status / body / header 做额外逻辑时请手写 `FromHttpResponse`。

use std::collections::HashSet;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Data, DeriveInput, Field, Fields, FieldsNamed, LitStr, Type, parse_macro_input};

/// 根据 `#[cos(...)]` 字段标注实现 `RequestOptions`
#[proc_macro_derive(CosOptions, attributes(cos))]
pub fn derive_cos_options(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// 根据 `#[cos(...)]` 字段标注实现 `FromResponseHeaders`
#[proc_macro_derive(FromResponseHeaders, attributes(cos))]
pub fn derive_from_response_headers(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_response_headers(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// 根据容器级 `#[cos(from_http = ...)]` 实现 `FromHttpResponse`
#[proc_macro_derive(FromHttpResponse, attributes(cos))]
pub fn derive_from_http_response(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_from_http_response(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

enum FromHttpMode {
    Xml,
    Json,
    Headers,
}

fn parse_cos_crate(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let mut custom: Option<syn::Path> = None;
    for attr in input.attrs.iter().filter(|a| a.path().is_ident("cos")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("crate") {
                let value: LitStr = meta.value()?.parse()?;
                if custom.is_some() {
                    return Err(meta.error("duplicate #[cos(crate = ...)]"));
                }
                let path: syn::Path = value.parse()?;
                custom = Some(path);
                Ok(())
            } else {
                // 跳过同一 #[cos(...)] 内的其他容器属性（如 from_http = "..."）
                if meta.input.peek(syn::Token![=]) {
                    let _: syn::Expr = meta.value()?.parse()?;
                }
                Ok(())
            }
        })?;
    }
    if let Some(path) = custom {
        Ok(quote! { #path })
    } else if std::env::var("CARGO_PKG_NAME").as_deref() == Ok("tencent-cloud-cos") {
        Ok(quote! { crate })
    } else {
        Ok(quote! { ::tencent_cloud_cos })
    }
}

fn parse_from_http_mode(input: &DeriveInput) -> syn::Result<FromHttpMode> {
    let mut mode = None;
    for attr in input.attrs.iter().filter(|a| a.path().is_ident("cos")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("from_http") {
                let value: LitStr = meta.value()?.parse()?;
                if mode.is_some() {
                    return Err(meta.error("duplicate #[cos(from_http = ...)]"));
                }
                mode = Some(match value.value().as_str() {
                    "xml" => FromHttpMode::Xml,
                    "json" => FromHttpMode::Json,
                    "headers" => FromHttpMode::Headers,
                    other => {
                        return Err(syn::Error::new(
                            value.span(),
                            format!(
                                r#"from_http must be "xml", "json", or "headers", got "{other}""#
                            ),
                        ));
                    }
                });
                Ok(())
            } else if meta.path.is_ident("crate") {
                let _: LitStr = meta.value()?.parse()?;
                Ok(())
            } else {
                Err(meta.error(
                    r#"unknown cos attribute for FromHttpResponse; expected from_http = "xml"|"json"|"headers" or crate = "...""#,
                ))
            }
        })?;
    }
    mode.ok_or_else(|| {
        syn::Error::new_spanned(
            &input.ident,
            r#"FromHttpResponse requires #[cos(from_http = "xml"|"json"|"headers")]"#,
        )
    })
}

fn expand_from_http_response(input: DeriveInput) -> syn::Result<TokenStream2> {
    if !matches!(input.data, Data::Struct(_)) {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "FromHttpResponse can only be derived for structs",
        ));
    }

    let cos_crate = parse_cos_crate(&input)?;
    let mode = parse_from_http_mode(&input)?;
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let body = match mode {
        FromHttpMode::Xml => quote! {
            fn from_http(
                _: u16,
                _: &::http::HeaderMap,
                body: ::bytes::Bytes,
            ) -> #cos_crate::CosResult<Self> {
                ::core::result::Result::Ok(::quick_xml::de::from_reader(body.as_ref())?)
            }
        },
        FromHttpMode::Json => quote! {
            fn from_http(
                _: u16,
                _: &::http::HeaderMap,
                body: ::bytes::Bytes,
            ) -> #cos_crate::CosResult<Self> {
                ::core::result::Result::Ok(::serde_json::from_slice(body.as_ref())?)
            }
        },
        FromHttpMode::Headers => quote! {
            fn from_http(
                _: u16,
                headers: &::http::HeaderMap,
                _: ::bytes::Bytes,
            ) -> #cos_crate::CosResult<Self> {
                #cos_crate::FromResponseHeaders::from_headers(headers)
            }
        },
    };

    Ok(quote! {
        impl #impl_generics #cos_crate::FromHttpResponse for #name #ty_generics #where_clause {
            #body
        }
    })
}

/// HTTP header 名允许的符号（RFC 9110 token），字母数字另行判断
const HEADER_TOKEN_SYMBOLS: &[u8] = b"!#$%&'*+-.^_`|~";

enum Location {
    Header(LitStr),
    HeaderPrefix(LitStr),
    Query(LitStr),
    Form(LitStr),
    FormPrefix(LitStr),
    Body(BodyKind),
    Flatten,
    Skip,
}

enum BodyKind {
    Xml,
    Raw,
}

/// 要求输入为具名字段的结构体
fn named_fields<'a>(input: &'a DeriveInput, derive: &str) -> syn::Result<&'a FieldsNamed> {
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            format!("{derive} can only be derived for structs"),
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            format!("{derive} requires a struct with named fields"),
        ));
    };
    Ok(fields)
}

fn expand(input: DeriveInput) -> syn::Result<TokenStream2> {
    let cos_crate = parse_cos_crate(&input)?;
    let fields = named_fields(&input, "CosOptions")?;

    let mut headers = HashSet::new();
    let mut queries = HashSet::new();
    let mut forms = HashSet::new();
    let mut has_body = false;
    let mut stmts = Vec::with_capacity(fields.named.len());

    for field in &fields.named {
        let location = parse_location(field)?;
        match &location {
            Location::Header(name) if !headers.insert(name.value()) => {
                return Err(syn::Error::new(name.span(), "duplicate header name"));
            }
            Location::Query(name) if !queries.insert(name.value()) => {
                return Err(syn::Error::new(name.span(), "duplicate query name"));
            }
            Location::Form(name) if !forms.insert(name.value()) => {
                return Err(syn::Error::new(name.span(), "duplicate form name"));
            }
            Location::Body(_) if has_body => {
                return Err(syn::Error::new_spanned(
                    &field.ident,
                    "only one field can be marked as #[cos(body = ...)]",
                ));
            }
            Location::Body(_) => has_body = true,
            _ => {}
        }
        if let Some(stmt) = field_stmt(field, &location, &cos_crate) {
            stmts.push(stmt);
        }
    }

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #cos_crate::RequestOptions for #name #ty_generics #where_clause {
            #[allow(unused_variables)]
            fn apply(&self, parts: &mut #cos_crate::RequestParts) -> #cos_crate::CosResult<()> {
                #(#stmts)*
                ::core::result::Result::Ok(())
            }
        }
    })
}

fn expand_response_headers(input: DeriveInput) -> syn::Result<TokenStream2> {
    let cos_crate = parse_cos_crate(&input)?;
    let fields = named_fields(&input, "FromResponseHeaders")?;

    let mut headers = HashSet::new();
    let mut inits = Vec::with_capacity(fields.named.len());

    for field in &fields.named {
        let location = parse_location(field)?;
        let ident = &field.ident;
        let optional = is_option(&field.ty);

        let value = match &location {
            Location::Header(name) => {
                if !headers.insert(name.value()) {
                    return Err(syn::Error::new(name.span(), "duplicate header name"));
                }
                if optional {
                    quote! { #cos_crate::response_header_optional(__headers, #name)? }
                } else {
                    quote! { #cos_crate::response_header_required(__headers, #name)? }
                }
            }
            Location::HeaderPrefix(prefix) => {
                let pairs =
                    quote! { #cos_crate::response_headers_with_prefix(__headers, #prefix)? };
                if optional {
                    quote! {{
                        let __pairs = #pairs;
                        if __pairs.is_empty() {
                            ::core::option::Option::None
                        } else {
                            ::core::option::Option::Some(
                                ::core::iter::IntoIterator::into_iter(__pairs).collect(),
                            )
                        }
                    }}
                } else {
                    quote! { ::core::iter::IntoIterator::into_iter(#pairs).collect() }
                }
            }
            Location::Flatten => {
                if optional {
                    return Err(syn::Error::new_spanned(
                        &field.ty,
                        "#[cos(flatten)] field must not be Option in FromResponseHeaders",
                    ));
                }
                quote! { #cos_crate::FromResponseHeaders::from_headers(__headers)? }
            }
            Location::Skip => quote! { ::core::default::Default::default() },
            Location::Query(name) => {
                return Err(syn::Error::new(
                    name.span(),
                    "#[cos(query = ...)] is not supported by FromResponseHeaders",
                ));
            }
            Location::Form(name) => {
                return Err(syn::Error::new(
                    name.span(),
                    "#[cos(form = ...)] is not supported by FromResponseHeaders",
                ));
            }
            Location::FormPrefix(prefix) => {
                return Err(syn::Error::new(
                    prefix.span(),
                    "#[cos(form_prefix = ...)] is not supported by FromResponseHeaders",
                ));
            }
            Location::Body(_) => {
                return Err(syn::Error::new_spanned(
                    ident,
                    "#[cos(body = ...)] is not supported by FromResponseHeaders",
                ));
            }
        };
        inits.push(quote! { #ident: #value });
    }

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #cos_crate::FromResponseHeaders for #name #ty_generics #where_clause {
            #[allow(unused_variables)]
            fn from_headers(__headers: &::http::HeaderMap) -> #cos_crate::CosResult<Self> {
                ::core::result::Result::Ok(Self { #(#inits),* })
            }
        }
    })
}

/// 解析字段上的 `#[cos(...)]`，要求有且仅有一个位置标注
fn parse_location(field: &Field) -> syn::Result<Location> {
    let mut location = None;
    for attr in field.attrs.iter().filter(|a| a.path().is_ident("cos")) {
        attr.parse_nested_meta(|meta| {
            let parsed = if meta.path.is_ident("header") {
                let name: LitStr = meta.value()?.parse()?;
                validate_header_name(&name)?;
                Location::Header(name)
            } else if meta.path.is_ident("header_prefix") {
                let prefix: LitStr = meta.value()?.parse()?;
                validate_header_name(&prefix)?;
                Location::HeaderPrefix(prefix)
            } else if meta.path.is_ident("query") {
                let name: LitStr = meta.value()?.parse()?;
                if name.value().is_empty() {
                    return Err(syn::Error::new(name.span(), "query name must not be empty"));
                }
                Location::Query(name)
            } else if meta.path.is_ident("form") {
                let name: LitStr = meta.value()?.parse()?;
                if name.value().is_empty() {
                    return Err(syn::Error::new(name.span(), "form name must not be empty"));
                }
                Location::Form(name)
            } else if meta.path.is_ident("form_prefix") {
                let prefix: LitStr = meta.value()?.parse()?;
                if prefix.value().is_empty() {
                    return Err(syn::Error::new(
                        prefix.span(),
                        "form_prefix must not be empty",
                    ));
                }
                Location::FormPrefix(prefix)
            } else if meta.path.is_ident("body") {
                let kind: LitStr = meta.value()?.parse()?;
                match kind.value().as_str() {
                    "xml" => Location::Body(BodyKind::Xml),
                    "raw" => Location::Body(BodyKind::Raw),
                    _ => {
                        return Err(syn::Error::new(
                            kind.span(),
                            r#"body must be "xml" or "raw""#,
                        ));
                    }
                }
            } else if meta.path.is_ident("flatten") {
                Location::Flatten
            } else if meta.path.is_ident("skip") {
                Location::Skip
            } else {
                return Err(meta.error(
                    "unknown cos attribute, expected one of: \
                     header, header_prefix, query, form, form_prefix, body, flatten, skip",
                ));
            };
            if location.is_some() {
                return Err(meta.error("a field can only have one #[cos(...)] location"));
            }
            location = Some(parsed);
            Ok(())
        })?;
    }
    location.ok_or_else(|| {
        syn::Error::new_spanned(
            &field.ident,
            "missing #[cos(...)] attribute, use #[cos(skip)] to ignore this field",
        )
    })
}

/// 编译期校验 header 名：非空、全小写、仅含 HTTP token 字符
fn validate_header_name(name: &LitStr) -> syn::Result<()> {
    let value = name.value();
    if value.is_empty() {
        return Err(syn::Error::new(
            name.span(),
            "header name must not be empty",
        ));
    }
    for c in value.chars() {
        if c.is_ascii_uppercase() {
            return Err(syn::Error::new(
                name.span(),
                "header name must be lowercase",
            ));
        }
        let valid = c.is_ascii_lowercase()
            || c.is_ascii_digit()
            || (c.is_ascii() && HEADER_TOKEN_SYMBOLS.contains(&(c as u8)));
        if !valid {
            return Err(syn::Error::new(
                name.span(),
                format!("invalid character {c:?} in header name"),
            ));
        }
    }
    Ok(())
}

/// 为单个字段生成写入语句，`Option<T>` 仅在 `Some` 时写入
fn field_stmt(
    field: &Field,
    location: &Location,
    cos_crate: &TokenStream2,
) -> Option<TokenStream2> {
    let apply = match location {
        Location::Header(name) => quote! { parts.insert_header(#name, __value)?; },
        Location::HeaderPrefix(prefix) => quote! {
            for (__key, __val) in __value {
                parts.insert_prefixed_header(#prefix, __key, __val)?;
            }
        },
        Location::Query(name) => quote! { parts.insert_query(#name, __value); },
        Location::Form(name) => quote! { parts.insert_form(#name, __value); },
        Location::FormPrefix(prefix) => quote! {
            for (__key, __val) in __value {
                parts.insert_prefixed_form(#prefix, __key, __val);
            }
        },
        Location::Body(BodyKind::Xml) => quote! { parts.set_xml_body(__value)?; },
        Location::Body(BodyKind::Raw) => quote! {
            parts.set_body(::core::clone::Clone::clone(__value))?;
        },
        Location::Flatten => quote! { #cos_crate::RequestOptions::apply(__value, parts)?; },
        Location::Skip => return None,
    };

    let ident = &field.ident;
    Some(if is_option(&field.ty) {
        quote! {
            if let ::core::option::Option::Some(__value) = &self.#ident {
                #apply
            }
        }
    } else {
        quote! {
            {
                let __value = &self.#ident;
                #apply
            }
        }
    })
}

/// 按类型路径的最后一段判断是否为 `Option<T>`（类型别名无法识别）
fn is_option(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Path(p) if p.qself.is_none()
            && p.path.segments.last().is_some_and(|s| s.ident == "Option")
    )
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::*;

    fn expand_err(input: DeriveInput) -> String {
        match expand(input) {
            Ok(tokens) => panic!("expected error, got: {tokens}"),
            Err(e) => e.to_string(),
        }
    }

    #[test]
    fn test_expand_ok() {
        let tokens = expand(parse_quote! {
            struct Demo {
                #[cos(header = "x-cos-acl")]
                acl: Option<String>,
                #[cos(header_prefix = "x-cos-meta-")]
                meta: Option<BTreeMap<String, String>>,
                #[cos(query = "max-keys")]
                max_keys: u32,
                #[cos(body = "xml")]
                body: Option<Config>,
                #[cos(flatten)]
                inner: Option<Inner>,
                #[cos(skip)]
                ignored: String,
            }
        })
        .unwrap()
        .to_string();

        assert!(tokens.contains("impl :: tencent_cloud_cos :: RequestOptions for Demo"));
        assert!(tokens.contains("parts . insert_header (\"x-cos-acl\" , __value)"));
        assert!(
            tokens.contains("parts . insert_prefixed_header (\"x-cos-meta-\" , __key , __val)")
        );
        assert!(tokens.contains("parts . insert_query (\"max-keys\" , __value)"));
        assert!(tokens.contains("parts . set_xml_body (__value)"));
        assert!(
            tokens.contains(":: tencent_cloud_cos :: RequestOptions :: apply (__value , parts)")
        );
        assert!(!tokens.contains("ignored"));
    }

    #[test]
    fn test_expand_generics() {
        let tokens = expand(parse_quote! {
            struct Demo<'a, T: Display> where T: Clone {
                #[cos(query = "q")]
                q: &'a T,
            }
        })
        .unwrap()
        .to_string();
        assert!(tokens.contains(
            "impl < 'a , T : Display > :: tencent_cloud_cos :: RequestOptions for Demo < 'a , T > where T : Clone"
        ));
    }

    #[test]
    fn test_missing_attribute() {
        let err = expand_err(parse_quote! { struct Demo { a: Option<String> } });
        assert!(err.contains("missing #[cos(...)] attribute"), "{err}");
    }

    #[test]
    fn test_unknown_attribute() {
        let err = expand_err(parse_quote! { struct Demo { #[cos(unknown = "a")] a: String } });
        assert!(err.contains("unknown cos attribute"), "{err}");
    }

    #[test]
    fn test_multiple_locations() {
        let err = expand_err(parse_quote! {
            struct Demo { #[cos(header = "a", query = "a")] a: String }
        });
        assert!(err.contains("only have one"), "{err}");

        let err = expand_err(parse_quote! {
            struct Demo { #[cos(header = "a")] #[cos(skip)] a: String }
        });
        assert!(err.contains("only have one"), "{err}");
    }

    #[test]
    fn test_uppercase_header_name() {
        let err = expand_err(parse_quote! {
            struct Demo { #[cos(header = "Content-Type")] a: String }
        });
        assert!(err.contains("must be lowercase"), "{err}");
    }

    #[test]
    fn test_invalid_header_name() {
        for name in ["x cos", "x-cos:acl", "中文", ""] {
            let err = expand_err(parse_quote! {
                struct Demo { #[cos(header = #name)] a: String }
            });
            assert!(err.contains("header name"), "{name:?}: {err}");
        }
    }

    #[test]
    fn test_duplicate_names() {
        let err = expand_err(parse_quote! {
            struct Demo { #[cos(header = "a")] a: String, #[cos(header = "a")] b: String }
        });
        assert!(err.contains("duplicate header name"), "{err}");

        let err = expand_err(parse_quote! {
            struct Demo { #[cos(query = "a")] a: String, #[cos(query = "a")] b: String }
        });
        assert!(err.contains("duplicate query name"), "{err}");
    }

    #[test]
    fn test_body_rules() {
        let err = expand_err(parse_quote! {
            struct Demo { #[cos(body = "json")] a: String }
        });
        assert!(err.contains(r#"body must be "xml" or "raw""#), "{err}");

        let err = expand_err(parse_quote! {
            struct Demo { #[cos(body = "xml")] a: String, #[cos(body = "raw")] b: Bytes }
        });
        assert!(err.contains("only one field"), "{err}");
    }

    #[test]
    fn test_empty_query_name() {
        let err = expand_err(parse_quote! { struct Demo { #[cos(query = "")] a: String } });
        assert!(err.contains("query name must not be empty"), "{err}");
    }

    #[test]
    fn test_non_named_struct() {
        let err = expand_err(parse_quote! { struct Demo(String); });
        assert!(err.contains("named fields"), "{err}");

        let err = expand_err(parse_quote! { enum Demo { A } });
        assert!(err.contains("only be derived for structs"), "{err}");
    }

    fn expand_headers_err(input: DeriveInput) -> String {
        match expand_response_headers(input) {
            Ok(tokens) => panic!("expected error, got: {tokens}"),
            Err(e) => e.to_string(),
        }
    }

    #[test]
    fn test_expand_response_headers_ok() {
        let tokens = expand_response_headers(parse_quote! {
            struct Demo {
                #[cos(header = "x-cos-bucket-region")]
                region: Option<Region>,
                #[cos(header = "content-length")]
                size: u64,
                #[cos(header_prefix = "x-cos-meta-")]
                meta: Option<BTreeMap<String, String>>,
                #[cos(header_prefix = "x-cos-tag-")]
                tags: HashMap<String, String>,
                #[cos(flatten)]
                common: Common,
                #[cos(skip)]
                ignored: String,
            }
        })
        .unwrap()
        .to_string();

        assert!(tokens.contains("impl :: tencent_cloud_cos :: FromResponseHeaders for Demo"));
        assert!(tokens.contains(
            "region : :: tencent_cloud_cos :: response_header_optional (__headers , \"x-cos-bucket-region\") ?"
        ));
        assert!(tokens.contains(
            "size : :: tencent_cloud_cos :: response_header_required (__headers , \"content-length\") ?"
        ));
        assert!(tokens.contains(
            ":: tencent_cloud_cos :: response_headers_with_prefix (__headers , \"x-cos-meta-\") ?"
        ));
        assert!(tokens.contains(
            ":: tencent_cloud_cos :: response_headers_with_prefix (__headers , \"x-cos-tag-\") ?"
        ));
        assert!(tokens.contains(
            "common : :: tencent_cloud_cos :: FromResponseHeaders :: from_headers (__headers) ?"
        ));
        assert!(tokens.contains("ignored : :: core :: default :: Default :: default ()"));
    }

    #[test]
    fn test_response_headers_rejects_query_and_body() {
        let err = expand_headers_err(parse_quote! {
            struct Demo { #[cos(query = "a")] a: String }
        });
        assert!(
            err.contains("not supported by FromResponseHeaders"),
            "{err}"
        );

        let err = expand_headers_err(parse_quote! {
            struct Demo { #[cos(body = "xml")] a: String }
        });
        assert!(
            err.contains("not supported by FromResponseHeaders"),
            "{err}"
        );
    }

    #[test]
    fn test_response_headers_rejects_optional_flatten() {
        let err = expand_headers_err(parse_quote! {
            struct Demo { #[cos(flatten)] a: Option<Inner> }
        });
        assert!(err.contains("must not be Option"), "{err}");
    }

    #[test]
    fn test_response_headers_shared_rules() {
        let err = expand_headers_err(parse_quote! { struct Demo { a: String } });
        assert!(err.contains("missing #[cos(...)] attribute"), "{err}");

        let err = expand_headers_err(parse_quote! {
            struct Demo { #[cos(header = "a")] a: String, #[cos(header = "a")] b: String }
        });
        assert!(err.contains("duplicate header name"), "{err}");

        let err = expand_headers_err(parse_quote! {
            struct Demo { #[cos(header = "X-Cos-Region")] a: String }
        });
        assert!(err.contains("must be lowercase"), "{err}");

        let err = expand_headers_err(parse_quote! { enum Demo { A } });
        assert!(
            err.contains("FromResponseHeaders can only be derived for structs"),
            "{err}"
        );
    }

    #[test]
    fn test_is_option() {
        assert!(is_option(&parse_quote!(Option<String>)));
        assert!(is_option(&parse_quote!(std::option::Option<String>)));
        assert!(!is_option(&parse_quote!(String)));
        assert!(!is_option(&parse_quote!(Vec<Option<String>>)));
    }

    fn expand_http_err(input: DeriveInput) -> String {
        match expand_from_http_response(input) {
            Ok(tokens) => panic!("expected error, got: {tokens}"),
            Err(e) => e.to_string(),
        }
    }

    #[test]
    fn test_expand_from_http_xml() {
        let tokens = expand_from_http_response(parse_quote! {
            #[cos(from_http = "xml")]
            struct Demo {
                name: String,
            }
        })
        .unwrap()
        .to_string();
        assert!(tokens.contains("impl :: tencent_cloud_cos :: FromHttpResponse for Demo"));
        assert!(tokens.contains("quick_xml :: de :: from_reader"));
    }

    #[test]
    fn test_expand_from_http_headers() {
        let tokens = expand_from_http_response(parse_quote! {
            #[cos(from_http = "headers")]
            struct Demo {
                #[cos(header = "x-cos-request-id")]
                request_id: String,
            }
        })
        .unwrap()
        .to_string();
        assert!(tokens.contains("impl :: tencent_cloud_cos :: FromHttpResponse for Demo"));
        assert!(tokens.contains("FromResponseHeaders :: from_headers"));
    }

    #[test]
    fn test_from_http_requires_mode() {
        let err = expand_http_err(parse_quote! { struct Demo { name: String } });
        assert!(err.contains("requires #[cos(from_http"), "{err}");
    }

    #[test]
    fn test_from_http_rejects_invalid_mode() {
        let err = expand_http_err(parse_quote! {
            #[cos(from_http = "yaml")]
            struct Demo { name: String }
        });
        assert!(
            err.contains(r#"must be "xml", "json", or "headers""#),
            "{err}"
        );
    }

    #[test]
    fn test_expand_from_http_json() {
        let tokens = expand_from_http_response(parse_quote! {
            #[cos(from_http = "json")]
            struct Demo {
                name: String,
            }
        })
        .unwrap()
        .to_string();
        assert!(tokens.contains("impl :: tencent_cloud_cos :: FromHttpResponse for Demo"));
        assert!(tokens.contains("serde_json :: from_slice"));
    }

    #[test]
    fn test_from_http_rejects_enum() {
        let err = expand_http_err(parse_quote! {
            #[cos(from_http = "xml")]
            enum Demo { A }
        });
        assert!(
            err.contains("FromHttpResponse can only be derived for structs"),
            "{err}"
        );
    }

    #[test]
    fn test_custom_cos_crate_path() {
        let tokens = expand_from_http_response(parse_quote! {
            #[cos(from_http = "headers", crate = "my_cos::reexport")]
            struct Demo {
                #[cos(header = "etag")]
                etag: Option<String>,
            }
        })
        .unwrap()
        .to_string();
        assert!(tokens.contains("impl my_cos :: reexport :: FromHttpResponse for Demo"));
        assert!(tokens.contains("my_cos :: reexport :: FromResponseHeaders :: from_headers"));
    }
}
