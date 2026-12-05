use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, Result};

use crate::{krate::KRATE, lower};

/// 展開先の先頭に置く `use`
pub fn uses() -> TokenStream {
    quote! {
        #[allow(unused_imports)]
        use #KRATE::__private::{ToSym as _, __Idx as _};
    }
}

/// `prop!(..)`
pub fn prop_macro(input: TokenStream) -> Result<TokenStream> {
    let expr: Expr = syn::parse2(input)?;
    let expr = lower::unblock(lower::value(expr));
    let uses = uses();
    Ok(quote! {{
        #uses
        #KRATE::__private::__prop(#expr)
    }})
}

#[test]
fn show_prop() {
    let out = prop_macro(quote!((x + x).eq(x * 2))).unwrap();
    println!("{out}");
}
