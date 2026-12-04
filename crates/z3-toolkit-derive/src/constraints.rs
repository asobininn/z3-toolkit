use proc_macro2::TokenStream;
use quote::quote;
use syn::Result;

pub fn expand(input: TokenStream) -> Result<TokenStream> {
    Ok(quote! {
        #input
    })
}
