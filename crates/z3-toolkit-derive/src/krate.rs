use std::cell::RefCell;

use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{Ident, Result};

thread_local! {
    static CRATE_PATH: RefCell<Option<TokenStream>> = const {RefCell::new(None)};
}

#[allow(unused)]
pub const KRATE: CreatePath = CreatePath;
const LOCALS: [&str; 4] = ["__sink", "__src", "__e", "__v"];

#[allow(unused)]
pub struct CreatePath;
impl ToTokens for CreatePath {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        CRATE_PATH.with_borrow(|path| match path {
            Some(path) => tokens.extend(path.clone()),
            None => tokens.extend(quote!(::z3_toolkit)),
        })
    }
}

pub fn with_crate_path(
    input: TokenStream,
    f: impl FnOnce(TokenStream) -> Result<TokenStream>,
) -> Result<TokenStream> {
    let mut tokens = input.into_iter();
    let path = match tokens.next() {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => g.stream(),
        _ => unreachable!(),
    };
    let prev = CRATE_PATH.replace(Some(path));
    let out = f(tokens.collect());
    CRATE_PATH.set(prev);
    out.map(hygiene)
}

/// 展開が通るローカル変数の span を、定義も使用も mixed-site に揃える
fn hygiene(tokens: TokenStream) -> TokenStream {
    tokens
        .into_iter()
        .map(|tt| match tt {
            TokenTree::Ident(id) if LOCALS.contains(&id.to_string().as_str()) => {
                TokenTree::Ident(Ident::new(&id.to_string(), Span::mixed_site()))
            }
            TokenTree::Group(g) => {
                let mut out = Group::new(g.delimiter(), hygiene(g.stream()));
                out.set_span(g.span());
                TokenTree::Group(out)
            }
            tt => tt,
        })
        .collect()
}
