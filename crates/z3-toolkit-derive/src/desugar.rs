use proc_macro2::{Delimiter, Group, Punct, Spacing, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote, quote_spanned};
use syn::{Error, Expr, Ident, Result};

use crate::{krate::KRATE, lower};

pub type Tokens = Vec<TokenTree>;

/// 展開先の先頭に置く `use`
pub fn uses() -> TokenStream {
    quote! {
        #[allow(unused_imports)]
        use #KRATE::__private::{ToSym as _, __Idx as _, __Source as _};
        #[allow(unused_imports)]
        use #KRATE::Quantify as _;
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

fn block_full(content: TokenStream) -> Result<TokenStream> {
    let block = prop_block(content.into_iter().collect())?;
    rewrite_expr(block.into_token_stream())
}

pub fn expr_full(tokens: Tokens) -> Result<TokenStream> {
    let tokens = prep(tokens)?;
    rewrite_expr(tokens.into_iter().collect())
}

fn rewrite_expr(tokens: TokenStream) -> Result<TokenStream> {
    let expr: Expr = syn::parse2(tokens)?;
    Ok(lower::unblock(lower::value(expr)).into_token_stream())
}

/// 命題のブロック `{ 文; ..; 項目, 項目 }` を `{ 文; ..; (項目) && (項目) }` にする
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
        let needs = !single || block_like_len(&item).is_some_and(|n| n < item.len());
        if is_paren(&item) || !needs {
            out.extend(item);
        } else {
            out.extend([paren(item)]);
        }
    }
    Ok(Group::new(Delimiter::Brace, out))
}

/// 先頭のブロック式（`match`, `if` など）のトークン数。ブロック式で始まらなければ `None`
fn block_like_len(tokens: &[TokenTree]) -> Option<usize> {
    let is_brace =
        |tt: &TokenTree| matches!(tt, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace);
    match tokens.first()? {
        tt if is_brace(tt) => return Some(1),
        TokenTree::Ident(id)
            if ["match", "if", "loop", "while", "for", "unsafe"]
                .contains(&id.to_string().as_str()) => {}
        _ => return None,
    }
    let mut i = 0;
    loop {
        // 次の最上位の `{..}` まで。`else` が続けば、その先の `if ..{..}` か `{..}` も含める
        i += tokens[i..].iter().position(is_brace)? + 1;
        match tokens.get(i) {
            Some(TokenTree::Ident(id)) if id == "else" => i += 1,
            _ => return Some(i),
        }
    }
}

pub fn prep(tokens: Tokens) -> Result<Tokens> {
    let mut out: Tokens = Vec::new();
    // 次の最上位の `{..}` が命題のブロック
    let mut block_next = false;
    let mut arm_next = false;
    let mut i = 0;
    while i < tokens.len() {
        let arm = std::mem::take(&mut arm_next);
        if let Some((expanded, used)) = binding_at(&tokens, i, &out)? {
            out.extend(expanded);
            i += used;
            continue;
        }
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
    membership(out)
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

/// `x in D` → `__in(&x, &D)`
fn membership(mut tokens: Tokens) -> Result<Tokens> {
    loop {
        let Some(k) = find_membership(&tokens) else {
            return Ok(tokens);
        };
        let start = (0..k)
            .rev()
            .find(|&j| is_lhs_boundary(&tokens, j))
            .map_or(0, |j| j + 1);
        let end = (k + 1..tokens.len())
            .find(|&j| is_rhs_boundary(&tokens, j))
            .unwrap_or(tokens.len());
        if start == k || end == k + 1 {
            return Err(Error::new(
                tokens[k].span(),
                "Expressions are required on either side of `in`",
            ));
        }
        let lhs = rewrite_expr(tokens[start..k].iter().cloned().collect())?;
        let rhs: TokenStream = tokens[k + 1..end].iter().cloned().collect();
        let span = tokens[k].span();
        let expanded =
            done(quote_spanned!(span=> #KRATE::__private::__in(&(#lhs), (#rhs).__source())));
        tokens.splice(start..end, expanded);
    }
}

/// 束縛構文 `op(..) { .. }`. `(..)` の最上位に `in` があるものだけ
/// `op₁ (..) op₂ (..) { body }` ⇔ `op₁ (..) { op₂ (..) { body } }`
fn binding_at(
    tokens: &[TokenTree],
    i: usize,
    out: &[TokenTree],
) -> Result<Option<(Tokens, usize)>> {
    if is_punct(out.last(), ',', None) || is_punct(out.last(), ':', None) {
        return Ok(None);
    }
    let heads: Vec<_> = (i..).step_by(2).map_while(|j| head_at(tokens, j)).collect();
    let j = i + 2 * heads.len();
    let body = match tokens.get(j) {
        Some(TokenTree::Group(body))
            if !heads.is_empty() && body.delimiter() == Delimiter::Brace =>
        {
            body
        }
        _ => return Ok(None),
    };
    let body = block_full(body.stream())?;
    let expanded = heads
        .into_iter()
        .rev()
        .try_fold(body, |body, (op, head)| binding(op, head, body))?;
    Ok(Some((expanded.into_iter().collect(), j + 1 - i)))
}

enum Part {
    Arg(Tokens),
    Gen { pat: Tokens, source: Tokens },
    Guard(Tokens),
}
impl From<Tokens> for Part {
    fn from(part: Tokens) -> Self {
        match part.split_first() {
            Some((TokenTree::Ident(id), cond)) if id == "if" => Part::Guard(cond.to_vec()),
            _ => match top_in(&part) {
                Some(k) => Part::Gen {
                    pat: part[..k].to_vec(),
                    source: part[k + 1..].to_vec(),
                },
                None => Part::Arg(part),
            },
        }
    }
}

#[derive(Default)]
struct Head {
    args: Vec<Tokens>,
    gens: Vec<(Tokens, Tokens)>,
    guard: Option<Tokens>,
}
impl Head {
    fn push(mut self, part: Part) -> Result<Self> {
        use Part::*;
        match part {
            Arg(arg) if self.gens.is_empty() => self.args.push(arg),
            Arg(arg) => {
                return Err(err(
                    &arg,
                    "Arguments must be specified before the generators",
                ));
            }
            Gen { pat, source } if self.guard.is_none() => self.gens.push((pat, source)),
            Gen { pat, .. } => return Err(err(&pat, "Write the `if ..` condition last")),
            Guard(cond) => self.guard = Some(cond),
        }
        Ok(self)
    }
}

/// 束縛構文をメソッドの連鎖に脱糖する
///
/// ## Examples
/// ```text
/// exactly(2, i in 1..=3, j in 1..=i, if i != j) { i + j > 3 }
/// → {
///     let __src = __src(&(1..=3)).sigma(|__v: &_| { let i = __v.clone(); __src(&(1..=i)) });
///     let __src = __guard(&__src, |__e| { let (i, j) = __e; i != j });
///     __src.exactly(2, |__e| { let (i, j) = __e; i + j > 3 })
/// }
/// ```
fn binding(op: &Ident, head: &Group, body: TokenStream) -> Result<TokenStream> {
    let Head { args, gens, guard } = split_top(head.stream().into_iter().collect(), ',')
        .into_iter()
        .filter(|part| !part.is_empty())
        .map(Part::from)
        .try_fold(Head::default(), Head::push)?;
    let args = args
        .into_iter()
        .map(expr_full)
        .collect::<Result<Vec<_>>>()?;
    let span = op.span();
    let (pat, chain) = gens
        .into_iter()
        .map(|(pat, source)| generator(pat, source, span))
        .reduce(|(prev, chain), (pat, src)| {
            let chain = quote_spanned!(span=> #chain.sigma(|__v: &_| {
                #[allow(unused_variables)]
                let #prev = #KRATE::__private::ToSym::__sym(__v);
                #src
            }));
            (quote!((#prev, #pat)), chain)
        })
        .ok_or_else(|| Error::new(span, "Binding syntax requires the generator `x in D`"))?;
    let guard = match guard {
        Some(tokens) => {
            let cond = expr_full(tokens)?;
            quote_spanned!(span=> let __src = #KRATE::__private::__guard(&__src, |__e| {
                #[allow(unused_variables)]
                let #pat = __e;
                #cond
            });)
        }
        None => TokenStream::new(),
    };
    let expanded = quote_spanned!(span=> {
        #[allow(unused_imports)]
        use #KRATE::Quantify as _;
        let __src = #chain;
        #guard
        __src.#op(#(#args,)* |__e| {
            #[allow(unused_variables)]
            let #pat = __e;
            #body
        })
    });
    Ok(done(expanded).into_iter().collect())
}

fn head_at(tokens: &[TokenTree], j: usize) -> Option<(&Ident, &Group)> {
    match (tokens.get(j), tokens.get(j + 1)) {
        (Some(TokenTree::Ident(op)), Some(TokenTree::Group(head)))
            if !is_keyword(op)
                && head.delimiter() == Delimiter::Parenthesis
                && has_top_in(&head.stream().into_iter().collect::<Tokens>()) =>
        {
            Some((op, head))
        }
        _ => None,
    }
}

/// `pat in source` → `__src(&source)`
fn generator(pat: Tokens, source: Tokens, span: Span) -> (TokenStream, TokenStream) {
    let power = match pat.as_slice() {
        [TokenTree::Group(g)] if g.delimiter() == Delimiter::Bracket => {
            let n = split_top(g.stream().into_iter().collect(), ',')
                .into_iter()
                .filter(|p| !p.is_empty())
                .count();
            quote_spanned!(span=> .power::<#n>())
        }
        _ => TokenStream::new(),
    };
    let pat: TokenStream = pat.into_iter().collect();
    let source: TokenStream = source.into_iter().collect();
    (pat, quote_spanned!(span=> (#source).__source() #power))
}

/// ## Examples
/// ```text
/// `x <= y` → x, '<'(Joint), '='(Alone), y
/// is_punct(tokens.get(1), '<', Some(Spacing::Joint)) == true
/// is_punct(tokens.get(1), '<', Some(Spacing::Alone)) == false  // `< =` なら true
/// is_punct(tokens.get(2), '=', None)                 == true
/// ```
fn is_punct(tt: Option<&TokenTree>, ch: char, spacing: Option<Spacing>) -> bool {
    matches!(tt, Some(TokenTree::Punct(p)) if p.as_char() == ch && spacing.is_none_or(|s| p.spacing() == s))
}

fn is_paren(tokens: &[TokenTree]) -> bool {
    matches!(tokens, [TokenTree::Group(g)] if g.delimiter() == Delimiter::Parenthesis)
}

fn is_lhs_boundary(tokens: &[TokenTree], j: usize) -> bool {
    match &tokens[j] {
        TokenTree::Punct(p) => match p.as_char() {
            ',' | ';' => true,
            '&' | '|' => j > 0 && is_punct(tokens.get(j - 1), p.as_char(), Some(Spacing::Joint)),
            '=' => {
                p.spacing() == Spacing::Alone
                    && !matches!(tokens.get(j.wrapping_sub(1)), Some(TokenTree::Punct(q)) if q.spacing() == Spacing::Joint)
            }
            '>' => is_punct(tokens.get(j.wrapping_sub(1)), '=', Some(Spacing::Joint)),
            _ => false,
        },
        TokenTree::Ident(id) => id == "if" || id == "else" || id == "return" || id == "let",
        _ => false,
    }
}

fn is_rhs_boundary(tokens: &[TokenTree], j: usize) -> bool {
    match &tokens[j] {
        TokenTree::Punct(p) => match p.as_char() {
            ',' | ';' => true,
            '&' | '|' => {
                p.spacing() == Spacing::Joint && is_punct(tokens.get(j + 1), p.as_char(), None)
            }
            '=' => p.spacing() == Spacing::Joint && is_punct(tokens.get(j + 1), '>', None),
            _ => false,
        },
        TokenTree::Group(g) => g.delimiter() == Delimiter::Brace,
        _ => false,
    }
}

fn is_keyword(id: &Ident) -> bool {
    matches!(
        id.to_string().as_str(),
        "if" | "else"
            | "for"
            | "while"
            | "loop"
            | "match"
            | "in"
            | "let"
            | "return"
            | "move"
            | "fn"
    )
}

fn find_membership(tokens: &[TokenTree]) -> Option<usize> {
    let mut in_for_head = false;
    for (k, tt) in tokens.iter().enumerate() {
        match tt {
            TokenTree::Ident(id) if id == "for" => in_for_head = true,
            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => in_for_head = false,
            TokenTree::Ident(id) if id == "in" && !in_for_head => return Some(k),
            _ => {}
        }
    }
    None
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

fn has_top_in(tokens: &[TokenTree]) -> bool {
    split_top(tokens.to_vec(), ',')
        .iter()
        .any(|part| top_in(part).is_some())
}

fn top_in(tokens: &[TokenTree]) -> Option<usize> {
    tokens
        .iter()
        .position(|tt| matches!(tt, TokenTree::Ident(id) if id == "in"))
}

pub fn take_head(tokens: &[TokenTree], mut i: usize) -> Result<(Tokens, usize)> {
    let mut head = Vec::new();
    while i < tokens.len() {
        if let Some((_, used)) = binding_at(tokens, i, &head)? {
            head.extend_from_slice(&tokens[i..i + used]);
            i += used;
            continue;
        }
        if matches!(&tokens[i], TokenTree::Group(g) if g.delimiter() == Delimiter::Brace) {
            return Ok((head, i));
        }
        head.push(tokens[i].clone());
        i += 1;
    }
    Err(err(&head, "`{ .. }` is required"))
}

fn done(tokens: TokenStream) -> Tokens {
    quote!(#KRATE::__done!(#tokens)).into_iter().collect()
}

pub fn err(tokens: &[TokenTree], msg: &str) -> Error {
    let span = tokens.first().map_or_else(Span::call_site, TokenTree::span);
    Error::new(span, msg)
}
