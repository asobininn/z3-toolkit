use proc_macro2::{Delimiter, Group, Punct, Spacing, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::{Expr, Result};

use crate::{krate::KRATE, lower};

type Tokens = Vec<TokenTree>;

/// 展開先の先頭に置く `use`
pub fn uses() -> TokenStream {
    quote! {
        #[allow(unused_imports)]
        use #KRATE::__private::{ToSym as _, __Idx as _};
    }
}

/// `prop!(..)`
pub fn prop_macro(input: TokenStream) -> Result<TokenStream> {
    let expr = block_full(input)?;
    let uses = uses();
    Ok(quote! {{
        #uses
        #KRATE::__private::__prop(#expr)
    }})
}

pub fn block_full(content: TokenStream) -> Result<TokenStream> {
    let block = prop_block(content.into_iter().collect())?;
    rewrite_expr(block.into_token_stream())
}

fn rewrite_expr(tokens: TokenStream) -> Result<TokenStream> {
    let expr: Expr = syn::parse2(tokens)?;
    Ok(lower::unblock(lower::value(expr)).into_token_stream())
}

/// 命題のブロック `{ 文; ..; 項目, 項目 }` を `{ 文; ..; (項目) && (項目) }` にする。
pub fn prop_block(content: Tokens) -> Result<Group> {
    let mut segments = split_top(content, ';');
    let items = segments.pop().unwrap_or_default();
    let mut out = TokenStream::new();
    for stmt in segments {
        out.extend(prep(stmt)?);
        out.extend([TokenTree::Punct(Punct::new(';', Spacing::Alone))]);
    }
    let items: Vec<Tokens> = split_top(items, ',')
        .into_iter()
        .filter(|i| !i.is_empty())
        .collect();
    if items.is_empty() {
        out.extend(quote!(true));
    }
    let single = items.len() == 1;
    for (k, item) in items.into_iter().enumerate() {
        if k > 0 {
            out.extend(and_and());
        }
        let item = prep(item)?;
        if single || is_paren(&item) {
            out.extend(item);
        } else {
            out.extend([paren(item)]);
        }
    }
    Ok(Group::new(Delimiter::Brace, out))
}

fn prep(tokens: Tokens) -> Result<Tokens> {
    let mut out: Tokens = Vec::new();
    // 次の最上位の `{..}` が命題のブロック
    let mut block_next = false;
    let mut arm_next = false;
    let mut i = 0;
    while i < tokens.len() {
        let arm = std::mem::take(&mut arm_next);
        if let Some((expanded, used)) = implies_at(&tokens, i)? {
            out.push(expanded);
            i += used;
            continue;
        }
        let tt = tokens[i].clone();
        i += 1;
        match &tt {
            TokenTree::Ident(id) if id == "if" || id == "else" || id == "for" => {
                block_next = true;
                out.push(tt);
            }
            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace && (block_next || arm) => {
                block_next = false;
                let mut block = prop_block(g.stream().into_iter().collect())?;
                block.set_span(g.span());
                out.push(TokenTree::Group(block));
            }
            TokenTree::Group(g) => {
                if g.delimiter() == Delimiter::Brace {
                    block_next = false;
                }
                let inner = prep(g.stream().into_iter().collect())?;
                let mut group = Group::new(g.delimiter(), inner.into_iter().collect());
                group.set_span(g.span());
                out.push(TokenTree::Group(group));
            }
            TokenTree::Punct(p)
                if p.as_char() == '>' && is_punct(out.last(), '=', Some(Spacing::Joint)) =>
            {
                arm_next = true;
                out.push(tt);
            }
            _ => out.push(tt),
        }
    }
    Ok(out)
}

/// `{ p } implies { q }` → `(!{ p } || { q })`
fn implies_at(tokens: &[TokenTree], i: usize) -> Result<Option<(TokenTree, usize)>> {
    let (Some(TokenTree::Group(lhs)), Some(TokenTree::Ident(kw)), Some(TokenTree::Group(rhs))) =
        (tokens.get(i), tokens.get(i + 1), tokens.get(i + 2))
    else {
        return Ok(None);
    };
    if kw != "implies" || lhs.delimiter() != Delimiter::Brace || rhs.delimiter() != Delimiter::Brace
    {
        return Ok(None);
    }
    let p = prop_block(lhs.stream().into_iter().collect())?;
    let q = prop_block(rhs.stream().into_iter().collect())?;
    let span = kw.span();
    let expanded = quote_spanned!(span=> !#p || #q);
    Ok(Some((paren(expanded.into_iter().collect()), 3)))
}

fn is_punct(tt: Option<&TokenTree>, ch: char, spacing: Option<Spacing>) -> bool {
    matches!(tt, Some(TokenTree::Punct(p)) if p.as_char() == ch && spacing.is_none_or(|s| p.spacing() == s))
}

fn is_paren(tokens: &[TokenTree]) -> bool {
    matches!(tokens, [TokenTree::Group(g)] if g.delimiter() == Delimiter::Parenthesis)
}

fn paren(tokens: Tokens) -> TokenTree {
    TokenTree::Group(Group::new(
        Delimiter::Parenthesis,
        tokens.into_iter().collect(),
    ))
}

fn and_and() -> [TokenTree; 2] {
    [
        TokenTree::Punct(Punct::new('&', Spacing::Joint)),
        TokenTree::Punct(Punct::new('&', Spacing::Alone)),
    ]
}

fn split_top(tokens: Tokens, sep: char) -> Vec<Tokens> {
    tokens.into_iter().fold(vec![Vec::new()], |mut out, tt| {
        if matches!(&tt, TokenTree::Punct(p) if p.as_char() == sep) {
            out.push(Vec::new());
        } else {
            out.last_mut().unwrap().push(tt);
        }
        out
    })
}
