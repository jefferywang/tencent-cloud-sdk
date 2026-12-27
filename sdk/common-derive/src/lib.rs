//! `tencent-cloud-common` 的过程宏。
//!
//! 业务代码通过 `tencent-cloud-common` 使用 [`GetClientToken`](macro@GetClientToken)，
//! 不必直接依赖本 crate。

#![warn(missing_docs)]

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Type, parse_macro_input};

/// 为带有 `client_token` 字段的类型实现 `GetClientToken`。
///
/// 支持的字段类型：`String`、`Option<String>`。
#[proc_macro_derive(GetClientToken)]
pub fn derive_get_client_token(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    &input.ident,
                    "GetClientToken 只能派生在具名字段的结构体上",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "GetClientToken 只能派生在结构体上",
            ));
        }
    };

    let field = fields
        .iter()
        .find(|field| {
            field
                .ident
                .as_ref()
                .is_some_and(|ident| ident == "client_token")
        })
        .ok_or_else(|| {
            syn::Error::new_spanned(&input.ident, "GetClientToken 需要名为 client_token 的字段")
        })?;

    let getter = client_token_getter(&field.ty)?;
    let crate_path = client_token_crate_path();

    Ok(quote! {
        impl #impl_generics #crate_path::GetClientToken for #name #ty_generics #where_clause {
            fn get_client_token(&self) -> Option<&str> {
                #getter
            }
        }
    })
}

fn client_token_getter(ty: &Type) -> syn::Result<proc_macro2::TokenStream> {
    if is_string(ty) {
        return Ok(quote!(Some(self.client_token.as_str())));
    }
    if is_option_string(ty) {
        return Ok(quote!(self.client_token.as_deref()));
    }
    Err(syn::Error::new_spanned(
        ty,
        "client_token 字段类型必须是 String 或 Option<String>",
    ))
}

fn is_string(ty: &Type) -> bool {
    type_ident(ty).is_some_and(|ident| ident == "String")
}

fn is_option_string(ty: &Type) -> bool {
    let Type::Path(path) = ty else {
        return false;
    };
    let Some(segment) = path.path.segments.last() else {
        return false;
    };
    if segment.ident != "Option" {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
        return false;
    };
    match args.args.first() {
        Some(syn::GenericArgument::Type(inner)) => is_string(inner),
        _ => false,
    }
}

fn type_ident(ty: &Type) -> Option<&syn::Ident> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|segment| &segment.ident),
        _ => None,
    }
}

fn client_token_crate_path() -> proc_macro2::TokenStream {
    if std::env::var("CARGO_CRATE_NAME").ok().as_deref() == Some("tencent_cloud_common") {
        quote!(crate)
    } else {
        quote!(::tencent_cloud_common)
    }
}
