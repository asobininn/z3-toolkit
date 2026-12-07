use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use quote::{quote, quote_spanned};
use syn::{Block, Error, Result};

use crate::{
    desugar::{Tokens, err, expr_full, prep, take_head, uses},
    krate::KRATE,
    lower::block_stmts,
};

/// `constraints!(target, entries`
pub fn expand(input: TokenStream) -> Result<TokenStream> {
    let tokens: Tokens = input.into_iter().collect();
    let semi = tokens
        .iter()
        .position(|tt| matches!(tt, TokenTree::Punct(p) if p.as_char() == ';'))
        .ok_or_else(|| {
            Error::new(
                Span::call_site(),
                "Write it as `constraints!(s; entry, ..)`",
            )
        })?;
    let target: TokenStream = tokens[..semi].iter().cloned().collect();
    let entries = entries(&tokens[semi + 1..])?;
    let uses = uses();
    Ok(quote! {{
        #uses
        #[allow(unused_imports)]
        use #KRATE::__private::Sink as _;
        let __sink: &mut dyn #KRATE::__private::Sink = (#target).__as_sink();
        #entries
    }})
}

fn entries(tokens: &[TokenTree]) -> Result<TokenStream> {
    let mut out = TokenStream::new();
    let mut i = 0;
    while i < tokens.len() {
        match &tokens[i] {
            TokenTree::Punct(p) if p.as_char() == ',' => i += 1,
            TokenTree::Ident(id) if id == "for" => {
                let (head, k) = take_head(tokens, i + 1)?;
                let body = entries(&group_tokens(&tokens[k]))?;
                let head: TokenStream = head.into_iter().collect();
                let span = id.span();
                out.extend(quote_spanned!(span=> for #head { #body }));
                i = k + 1;
            }
            TokenTree::Ident(id) if id == "if" => {
                let (expanded, next) = if_entry(tokens, i)?;
                out.extend(expanded);
                i = next;
            }
            TokenTree::Ident(id) if id == "let" => {
                let end = (i..tokens.len())
                    .find(|&j| matches!(&tokens[j], TokenTree::Punct(p) if p.as_char() == ';'))
                    .ok_or_else(|| err(&tokens[i..], "End `let` with `;`"))?;
                out.extend(let_stmt(&tokens[i..=end])?);
                i = end + 1;
            }
            _ => {
                let end = (i..tokens.len())
                    .find(|&j| matches!(&tokens[j], TokenTree::Punct(p) if p.as_char() == ','))
                    .unwrap_or(tokens.len());
                out.extend(item(&tokens[i..end])?);
                i = end;
            }
        }
    }
    Ok(out)
}

/// `let pat = e;` の葉を clone して文にする
fn let_stmt(tokens: &[TokenTree]) -> Result<TokenStream> {
    let stmt: TokenStream = prep(tokens.to_vec())?.into_iter().collect();
    let block: Block = syn::parse2(quote!({ #stmt }))?;
    let stmts = block_stmts(block).stmts;
    Ok(quote!(#(#stmts)*))
}

/// `"name": e` か `e`
fn item(tokens: &[TokenTree]) -> Result<TokenStream> {
    let span = tokens[0].span();
    let (label, expr) = match tokens {
        [TokenTree::Literal(lit), TokenTree::Punct(colon), rest @ ..]
            if colon.as_char() == ':' && lit.to_string().starts_with('"') =>
        {
            (Some(lit.clone()), rest)
        }
        _ => (None, tokens),
    };
    if expr.is_empty() {
        return Err(err(tokens, "A proposition is required after the label"));
    }
    let expr = expr_full(expr.to_vec())?;
    let prop = quote_spanned!(span=> #KRATE::__private::__prop(#expr));
    Ok(match label {
        Some(label) => quote_spanned!(span=> __sink.__add(#prop.label(#label));),
        None => quote_spanned!(span=> __sink.__add(#prop);),
    })
}

fn if_entry(tokens: &[TokenTree], i: usize) -> Result<(TokenStream, usize)> {
    let span = tokens[i].span();
    let (cond, k) = take_head(tokens, i + 1)?;
    let then = entries(&group_tokens(&tokens[k]))?;
    let mut next = k + 1;
    let mut other = TokenStream::new();
    if matches!(tokens.get(next), Some(TokenTree::Ident(id)) if id == "else") {
        match tokens.get(next + 1) {
            Some(TokenTree::Ident(id)) if id == "if" => {
                let (expanded, after) = if_entry(tokens, next + 1)?;
                other = expanded;
                next = after;
            }
            Some(tt @ TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {
                other = entries(&group_tokens(tt))?;
                next += 2;
            }
            _ => {
                return Err(err(
                    &tokens[next..],
                    "`else` must be followed by `{ .. }` or `if`",
                ));
            }
        }
    }
    let is_let = matches!(cond.first(), Some(TokenTree::Ident(id)) if id == "let");
    let expanded = if is_let {
        let cond: TokenStream = cond.into_iter().collect();
        // 空の `else {}` は出さない(clippy::needless_else)
        let other = (!other.is_empty()).then(|| quote_spanned!(span=> else { #other }));
        quote_spanned!(span=> if #cond { #then } #other)
    } else {
        let cond = expr_full(cond)?;
        let sink = quote!(__sink: &mut dyn #KRATE::__private::Sink);
        quote_spanned!(span=> #KRATE::__private::AddIf::__add_if(
            #cond,
            &mut *__sink,
            |#sink| { #then },
            |#sink| { #other },
        );)
    };
    Ok((expanded, next))
}

fn group_tokens(tt: &TokenTree) -> Tokens {
    match tt {
        TokenTree::Group(g) => g.stream().into_iter().collect(),
        _ => vec![tt.clone()],
    }
}
