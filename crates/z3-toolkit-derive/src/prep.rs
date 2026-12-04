use proc_macro2::TokenStream;
use quote::quote;
use syn::Result;

pub fn prop_macro(input: TokenStream) -> Result<TokenStream> {
    Ok(quote! {
        #input
    })
}
