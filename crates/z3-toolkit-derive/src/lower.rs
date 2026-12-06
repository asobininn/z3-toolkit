use proc_macro2::Span;
use quote::quote_spanned;
use syn::{
    Arm, BinOp, Block, Expr, ExprBinary, ExprBlock, ExprForLoop, ExprIf, ExprMatch, ExprPath,
    Ident, Lit, Pat, Stmt, UnOp, parse_quote_spanned, spanned::Spanned,
};

use crate::krate::KRATE;

pub fn value(expr: Expr) -> Expr {
    match expr {
        Expr::Path(path) if is_var(&path) => sym(Expr::Path(path)),
        Expr::Field(mut field) => {
            *field.base = inner(*field.base);
            sym(Expr::Field(field))
        }
        expr => inner(expr),
    }
}

pub fn inner(expr: Expr) -> Expr {
    use Expr::*;
    match expr {
        Binary(binary) => binary_expr(binary),
        Unary(mut unary) => {
            if !matches!(unary.op, UnOp::Deref(_)) {
                *unary.expr = value(*unary.expr);
            }
            Unary(unary)
        }
        Paren(mut paren) => {
            *paren.expr = value(*paren.expr);
            Paren(paren)
        }
        Group(mut group) => {
            *group.expr = value(*group.expr);
            Group(group)
        }
        Call(mut call) => {
            call.args = call.args.into_iter().map(value).collect();
            Call(call)
        }
        MethodCall(mut call) => {
            *call.receiver = inner(*call.receiver);
            call.args = call.args.into_iter().map(value).collect();
            MethodCall(call)
        }
        Index(index) => {
            let span = index.bracket_token.span.join();
            let (base, key) = (inner(*index.expr), value(*index.index));
            parse_quote_spanned!(span=> (#base).__idx(&(#key)))
        }
        If(expr_if) => if_expr(expr_if),
        Match(expr_match) => match_expr(expr_match),
        ForLoop(expr_for) => for_expr(expr_for),
        Block(mut block) => {
            block.block = block_stmts(block.block);
            Block(block)
        }
        Closure(mut closure) => {
            *closure.body = value(*closure.body);
            Closure(closure)
        }
        Tuple(mut tuple) => {
            tuple.elems = tuple.elems.into_iter().map(value).collect();
            Tuple(tuple)
        }
        Array(mut array) => {
            array.elems = array.elems.into_iter().map(value).collect();
            Array(array)
        }
        Range(mut range) => {
            range.start = range.start.map(|e| Box::new(value(*e)));
            range.end = range.end.map(|e| Box::new(value(*e)));
            Range(range)
        }
        Cast(mut cast) => {
            *cast.expr = value(*cast.expr);
            Cast(cast)
        }
        Struct(mut lit) => {
            for field in &mut lit.fields {
                field.expr = value(field.expr.clone());
            }
            Struct(lit)
        }
        Return(mut ret) => {
            ret.expr = ret.expr.map(|e| Box::new(value(*e)));
            Return(ret)
        }
        Break(mut brk) => {
            brk.expr = brk.expr.map(|e| Box::new(value(*e)));
            Break(brk)
        }
        Let(mut e) => {
            *e.expr = inner(*e.expr);
            Let(e)
        }
        expr => expr,
    }
}

pub fn block_stmts(mut block: Block) -> Block {
    for stmt in &mut block.stmts {
        match stmt {
            Stmt::Local(local) => {
                if let Some(init) = &mut local.init {
                    *init.expr = value((*init.expr).clone());
                }
            }
            Stmt::Expr(expr, _) => *expr = value(expr.clone()),
            Stmt::Item(_) | Stmt::Macro(_) => {}
        }
    }
    block
}

/// 小文字で始まる1語のパスだけを葉とみなす
fn is_var(path: &ExprPath) -> bool {
    let p = &path.path;
    if path.qself.is_some() || p.leading_colon.is_some() || p.segments.len() != 1 {
        return false;
    }
    let seg = &p.segments[0];
    let name = seg.ident.to_string();
    seg.arguments.is_none()
        && name != "self"
        && name.starts_with(|c: char| c.is_lowercase() || c == '_')
}

/// 文のないブロック: `{e}` は `e` にする
pub fn unblock(expr: Expr) -> Expr {
    match expr {
        Expr::Block(block) if block.label.is_none() && is_single(&block.block) => {
            match block.block.stmts.into_iter().next() {
                Some(Stmt::Expr(expr, None)) => expr,
                _ => unreachable!(),
            }
        }
        expr => expr,
    }
}

fn is_single(block: &Block) -> bool {
    matches!(block.stmts.as_slice(), [Stmt::Expr(_, None)])
}

fn sym(expr: Expr) -> Expr {
    let span = expr.span();
    parse_quote_spanned!(span=> (#expr).__sym())
}

fn binary_expr(mut binary: ExprBinary) -> Expr {
    let span = binary.op.span();
    let lhs = value(*binary.left);
    let rhs = value(*binary.right);
    let p = quote_spanned!(span=> #KRATE::__private);
    use BinOp::*;
    match binary.op {
        Eq(_) => parse_quote_spanned!(span=> #p::__Eq::__eq(&(#lhs), &(#rhs))),
        Ne(_) => parse_quote_spanned!(span=> !#p::__Eq::__eq(&(#lhs), &(#rhs))),
        Lt(_) => parse_quote_spanned!(span=> #p::__Ord::__lt(&(#lhs), &(#rhs))),
        Gt(_) => parse_quote_spanned!(span=> #p::__Ord::__lt(&(#rhs), &(#lhs))),
        Le(_) => parse_quote_spanned!(span=> #p::__Ord::__le(&(#lhs), &(#rhs))),
        Ge(_) => parse_quote_spanned!(span=> #p::__Ord::__le(&(#rhs), &(#lhs))),
        BinOp::And(_) => {
            let (lhs, rhs) = (unparen(lhs), unparen(rhs));
            parse_quote_spanned!(span=> #p::__And::__and(#lhs, || #rhs))
        }
        BinOp::Or(_) => {
            let (lhs, rhs) = (unparen(lhs), unparen(rhs));
            parse_quote_spanned!(span=> #p::__Or::__or(#lhs, || #rhs))
        }
        _ => {
            *binary.left = lhs;
            *binary.right = rhs;
            Expr::Binary(binary)
        }
    }
}

fn unparen(expr: Expr) -> Expr {
    match expr {
        Expr::Paren(paren) => unparen(*paren.expr),
        expr => expr,
    }
}

fn if_expr(mut expr_if: ExprIf) -> Expr {
    let span = expr_if.if_token.span;
    if matches!(*expr_if.cond, Expr::Let(_)) {
        *expr_if.cond = inner(*expr_if.cond);
        expr_if.then_branch = block_stmts(expr_if.then_branch);
        if let Some((token, other)) = expr_if.else_branch.take() {
            let other = match inner(*other) {
                other @ (Expr::Block(_) | Expr::If(_)) => other,
                other => parse_quote_spanned!(span=> { #other }),
            };
            expr_if.else_branch = Some((token, Box::new(other)));
        }
        return Expr::If(expr_if);
    }
    let cond = value(*expr_if.cond);
    let then = unblock(Expr::Block(ExprBlock {
        attrs: Vec::new(),
        label: None,
        block: block_stmts(expr_if.then_branch),
    }));
    // else がなければ true を補う
    let other = match expr_if.else_branch {
        Some((_, other)) => unblock(inner(*other)),
        None => parse_quote_spanned!(span=> true),
    };
    let p = quote_spanned!(span=> #KRATE::__private);
    parse_quote_spanned!(span=> #p::__If::__if(
        #cond,
        || #KRATE::IntoSym::into_sym(#then),
        || #KRATE::IntoSym::into_sym(#other),
    ))
}

fn match_expr(expr_match: ExprMatch) -> Expr {
    let span = expr_match.match_token.span;
    let scrut = value(*expr_match.expr);
    let only_int_literals = expr_match.arms.iter().all(|arm| is_int_pattern(&arm.pat));
    let mut arms: Vec<Arm> = expr_match
        .arms
        .into_iter()
        .map(|mut arm| {
            if let Pat::Guard(pat_guard) = &mut arm.pat {
                *pat_guard.guard = value((*pat_guard.guard).clone());
            }
            let body = unblock(value(*arm.body));
            let body_span = body.span();
            *arm.body = parse_quote_spanned!(body_span=> #KRATE::IntoSym::into_sym(#body));
            arm.comma = Some(Default::default());
            arm
        })
        .collect();
    if only_int_literals {
        // 定義域を持つ整数の変数は要素だけを回すので、残りには来ない
        arms.push(parse_quote_spanned!(span=> #[allow(unreachable_patterns)] _ => ::core::unreachable!(),));
    }
    parse_quote_spanned!(span=> #KRATE::__private::__match(#scrut, |__v| match __v { #(#arms)* }))
}

fn is_int_pattern(pat: &Pat) -> bool {
    match pat {
        Pat::Lit(lit) => matches!(lit.lit, Lit::Int(_)),
        Pat::Range(_) => true,
        Pat::Or(or) => or.cases.iter().all(is_int_pattern),
        Pat::Paren(paren) => is_int_pattern(&paren.pat),
        _ => false,
    }
}

fn for_expr(expr_for: ExprForLoop) -> Expr {
    let span = expr_for.for_token.span;
    let ExprForLoop {
        label,
        pat,
        expr,
        body,
        ..
    } = expr_for;
    let body = unblock(Expr::Block(ExprBlock {
        attrs: Vec::new(),
        label: None,
        block: block_stmts(body),
    }));
    let ps = Ident::new("__ps", Span::mixed_site());
    parse_quote_spanned!(span=> {
        let mut #ps: ::std::vec::Vec<#KRATE::Prop> = ::std::vec::Vec::new();
        #label for #pat in #expr {
            #ps.push(#KRATE::__private::__prop(#body));
        }
        #KRATE::Prop::all(#ps)
    })
}
