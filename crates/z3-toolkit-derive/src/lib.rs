use proc_macro::TokenStream;

mod constraints;
mod derive;
mod krate;
mod prep;
mod rewrite;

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
