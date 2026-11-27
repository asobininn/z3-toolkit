use z3::ast::{Bool, Int};

use crate::term::{IntoTerm, Ordered, Sort, Term, TermError, prop::Prop};

impl Sort for bool {
    type Ast = Bool;

    fn new_const(name: &str) -> Self::Ast {
        Bool::new_const(name)
    }
    fn lit(&self) -> Self::Ast {
        Bool::from_bool(*self)
    }
    fn decode(ast: &Self::Ast) -> Result<Self, super::TermError> {
        ast.as_bool()
            .ok_or_else(|| TermError::Undetermined(ast.to_string()))
    }
    fn cases(_x: &super::Term<Self>) -> Vec<Self> {
        vec![false, true]
    }
}

impl Sort for i64 {
    type Ast = Int;

    fn new_const(name: &str) -> Self::Ast {
        Int::new_const(name)
    }
    fn lit(&self) -> Self::Ast {
        Int::from_i64(*self)
    }
    fn decode(ast: &Self::Ast) -> Result<Self, TermError> {
        ast.as_i64()
            .ok_or_else(|| TermError::Overflow(ast.to_string()))
    }
    fn contains_elems(x: &Term<Self>, elems: &[Self]) -> Prop {
        match interval(elems) {
            Some((lo, hi)) => x.ge(lo) & x.le(hi),
            None => Prop::any(elems.iter().map(|&e| x.eq(e))),
        }
    }
}

impl Ordered for i64 {
    fn lt(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool {
        lhs.lt(rhs)
    }

    fn le(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool {
        lhs.le(rhs)
    }
}

fn interval(elems: &[i64]) -> Option<(i64, i64)> {
    let mut sorted = elems.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let (&lo, &hi) = (sorted.first()?, sorted.last()?);
    (hi - lo + 1 == sorted.len() as i64).then_some((lo, hi))
}

impl IntoTerm<bool> for bool {
    fn into_term(self) -> Term<bool> {
        Term::lit(self)
    }
}

impl IntoTerm<i64> for i64 {
    fn into_term(self) -> Term<i64> {
        Term::lit(self)
    }
}
