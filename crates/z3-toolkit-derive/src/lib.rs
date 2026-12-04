use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

mod constraints;
mod derive;
mod krate;
mod prep;
mod rewrite;

#[proc_macro_derive(Encodable, attributes(encodable))]
pub fn derive_encodable(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    derive::encodable(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[doc(hidden)]
#[proc_macro]
pub fn __prop(input: TokenStream) -> TokenStream {
    krate::with_crate_path(input.into(), prep::prop_macro)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[doc(hidden)]
#[proc_macro]
pub fn __constraints(input: TokenStream) -> TokenStream {
    krate::with_crate_path(input.into(), constraints::expand)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
