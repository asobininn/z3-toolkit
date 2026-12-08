use std::fmt::{Debug, Display};

use num_rational::Ratio;
use z3::ast::{Bool, Int, Real};

use crate::{
    Encodable,
    term::{IntoTerm, Ordered, Sort, Term, TermError, prop::Prop, registry_cases},
};

/// Rational number (ℚ), as i64 / i64
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// assert_eq!(Q::new(1, 2).to_string(), "1/2");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Q(pub Ratio<i64>);

impl Q {
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert_eq!(Q::new(2, -4), Q::new(-1, 2));
    /// ```
    ///
    /// ## Panics
    /// If `den` = 0.
    pub fn new(num: i64, den: i64) -> Self {
        Self(Ratio::new(num, den))
    }
    /// p / q ↦ p
    pub fn numer(&self) -> i64 {
        *self.0.numer()
    }
    /// p / q ↦ q when q > 0
    pub fn denom(&self) -> i64 {
        *self.0.denom()
    }
}

impl From<i64> for Q {
    fn from(value: i64) -> Self {
        Self(Ratio::from_integer(value))
    }
}
impl From<Ratio<i64>> for Q {
    fn from(value: Ratio<i64>) -> Self {
        Self(value)
    }
}
impl Debug for Q {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}
impl Display for Q {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

/// ℤ, ℚ with +, −, ·
///
/// Sorts with arithmetic operators.
///
/// 算術の演算子を持つソート。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Rat.domain().fresh("x");
/// assert!(valid(&x.eq(Q::new(1, 2)), &(x.clone() + x).eq(1)).holds());
/// ```
pub trait Arith: Ordered {
    fn from_i64(value: i64) -> Self::Ast;
    /// x + y
    fn add(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast;
    /// x - y
    fn sub(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast;
    /// x ⬝ y
    fn mul(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast;
    /// -x
    fn neg(x: &Self::Ast) -> Self::Ast;
}

impl Sort for bool {
    type Ast = Bool;

    fn new_const(name: &str) -> Self::Ast {
        Bool::new_const(name)
    }
    fn lit(&self) -> Self::Ast {
        Bool::from_bool(*self)
    }
    fn read_ast(ast: &Self::Ast) -> Result<Self, super::TermError> {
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
    fn read_ast(ast: &Self::Ast) -> Result<Self, TermError> {
        ast.as_i64()
            .ok_or_else(|| TermError::Overflow(ast.to_string()))
    }
    /// x ∈ {lo, ..., hi} ⇔ lo ≤ x ∧ x ≤ hi; otherwise x ∈ S ⇔ ⋁_{e ∈ S} x = e.
    ///
    /// An interval needs two inequalities instead of n equalities:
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

    fn host_cmp(lhs: &Self, rhs: &Self) -> std::cmp::Ordering {
        lhs.cmp(rhs)
    }
}

impl Arith for i64 {
    fn from_i64(value: i64) -> Self::Ast {
        Int::from_i64(value)
    }
    fn add(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast {
        Int::add(&[lhs, rhs])
    }
    fn sub(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast {
        Int::sub(&[lhs, rhs])
    }
    fn mul(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast {
        Int::mul(&[lhs, rhs])
    }
    fn neg(x: &Self::Ast) -> Self::Ast {
        x.unary_minus()
    }
}

impl Sort for Q {
    type Ast = Real;

    fn new_const(name: &str) -> Self::Ast {
        Real::new_const(name)
    }
    fn lit(&self) -> Self::Ast {
        real(self.numer(), self.denom())
    }
    fn read_ast(ast: &Self::Ast) -> Result<Self, TermError> {
        let (num, den) = ast
            .as_rational()
            .ok_or_else(|| TermError::Irrational(ast.to_string()))?;
        Ok(Q::new(num, den))
    }
}

impl Ordered for Q {
    fn lt(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool {
        lhs.lt(rhs)
    }
    fn le(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool {
        lhs.le(rhs)
    }
    fn host_cmp(lhs: &Self, rhs: &Self) -> std::cmp::Ordering {
        lhs.cmp(rhs)
    }
}

impl Arith for Q {
    fn from_i64(value: i64) -> Self::Ast {
        real(value, 1)
    }
    fn add(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast {
        Real::add(&[lhs, rhs])
    }
    fn sub(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast {
        Real::sub(&[lhs, rhs])
    }
    fn mul(lhs: &Self::Ast, rhs: &Self::Ast) -> Self::Ast {
        Real::mul(&[lhs, rhs])
    }
    fn neg(x: &Self::Ast) -> Self::Ast {
        x.unary_minus()
    }
}

impl<E: Encodable> Sort for E {
    type Ast = Int;

    fn new_const(name: &str) -> Self::Ast {
        Int::new_const(name)
    }

    fn lit(&self) -> Self::Ast {
        Int::from_i64(
            i64::try_from(self.encode()).expect("The number of items exceeds the i64 limit"),
        )
    }

    fn read_ast(ast: &Self::Ast) -> Result<Self, TermError> {
        let n = ast
            .as_i64()
            .ok_or_else(|| TermError::Undetermined(ast.to_string()))?;
        usize::try_from(n).ok().and_then(E::decode).ok_or_else(|| {
            TermError::OutOfDomain(format!("Number {n} of {}", std::any::type_name::<E>()))
        })
    }

    fn intrinsic(x: &Self::Ast) -> Option<Bool> {
        let lo = x.ge(Int::from_i64(0));
        Some(match E::count() {
            Some(n) => Bool::and(&[lo, x.lt(Int::from_i64(n as i64))]),
            None => lo,
        })
    }

    fn contains_elems(x: &Term<Self>, elems: &[Self]) -> Prop {
        let codes: Vec<i64> = elems.iter().map(|e| e.encode() as i64).collect();
        if Self::count().is_some_and(|n| interval(&codes) == Some((0, n as i64 - 1))) {
            return Prop::from(true);
        }
        i64::contains_elems(&x.encode(), &codes)
    }

    fn cases(x: &Term<Self>) -> Vec<Self> {
        Self::all_values().unwrap_or_else(|| registry_cases(x))
    }

    fn whole_type_exact() -> bool {
        E::surjective()
    }
}

impl<E: Encodable> Ordered for E {
    fn lt(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool {
        lhs.lt(rhs)
    }
    fn le(lhs: &Self::Ast, rhs: &Self::Ast) -> Bool {
        lhs.le(rhs)
    }
    fn host_cmp(lhs: &Self, rhs: &Self) -> std::cmp::Ordering {
        lhs.encode().cmp(&rhs.encode())
    }
}

fn real(num: i64, den: i64) -> Real {
    Real::from_rational(num, den)
}

/// interval(S) = Some((lo, hi)) ⇔ set(S) = {lo, …, hi}
///
/// ```text
/// interval([3, 1, 2, 2]) = Some((1, 3)),  interval([1, 3]) = None
/// ```
fn interval(elems: &[i64]) -> Option<(i64, i64)> {
    let mut sorted = elems.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let (&lo, &hi) = (sorted.first()?, sorted.last()?);
    // computed in i128 to avoid overflow
    //(hi - lo + 1 == sorted.len() as i64).then_some((lo, hi))
    (hi as i128 - lo as i128 + 1 == sorted.len() as i128).then_some((lo, hi))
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
impl IntoTerm<Q> for Q {
    fn into_term(self) -> Term<Q> {
        Term::lit(self)
    }
}
impl IntoTerm<Q> for i64 {
    fn into_term(self) -> Term<Q> {
        Term::lit(Q::from(self))
    }
}
impl IntoTerm<Q> for Term<i64> {
    fn into_term(self) -> Term<Q> {
        self.to_q()
    }
}
impl IntoTerm<Q> for &Term<i64> {
    fn into_term(self) -> Term<Q> {
        self.to_q()
    }
}
impl<E: Encodable> IntoTerm<E> for E {
    fn into_term(self) -> Term<E> {
        Term::lit(self)
    }
}

impl From<i64> for Term<Q> {
    fn from(value: i64) -> Self {
        Term::lit(Q::from(value))
    }
}

impl<T: Arith> Term<T> {
    /// |x| = ite(x ≥ 0, x, -x)
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert!(equiv(&Term::lit(-3).abs(), &Term::lit(3)).holds());
    /// ```
    pub fn abs(&self) -> Self {
        let zero = Term::from_ast(T::from_i64(0));
        self.ge(zero).ite(self.clone(), -self.clone())
    }
}

impl Term<i64> {
    pub fn to_q(&self) -> Term<Q> {
        Term::from_ast(self.ast().to_real())
    }

    pub fn div_euclid(&self, rhs: impl IntoTerm<i64>) -> Term<i64> {
        Term::from_ast(self.ast.div(&*rhs.into_term().ast))
    }
}

impl Term<Q> {
    /// ⌊x⌋ = max{n ∈ ℤ | n ≤ x}
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert!(equiv(&Term::lit(Q::new(-3, 2)).floor(), &Term::lit(-2)).holds());
    /// ```
    pub fn floor(&self) -> Term<i64> {
        Term::from_ast(self.ast().to_int())
    }

    /// ⌈x⌉ = −⌊−x⌋, since n ≤ −x < n + 1 ⟹ −n − 1 < x ≤ −n
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert!(equiv(&Term::lit(Q::new(-3, 2)).ceil(), &Term::lit(-1)).holds());
    /// ```
    pub fn ceil(&self) -> Term<i64> {
        -(-self.clone()).floor()
    }

    /// trunc(x) = ite(x ≥ 0, ⌊x⌋, ⌈x⌉)
    ///
    /// # Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert!(equiv(&Term::lit(Q::new(-3, 2)).trunc(), &Term::lit(-1)).holds());
    /// ```
    pub fn trunc(&self) -> Term<i64> {
        self.ge(0).ite(self.floor(), self.ceil())
    }

    /// Whether x ∈ ℤ
    pub fn is_int(&self) -> Prop {
        Prop::from_ast(self.ast().is_int())
    }
}

impl<E: Encodable> Term<E> {
    /// ↑e ↦ ↑encode(e)
    ///
    /// The code as an integer term.
    ///
    /// 番号を整数の項として取り出す。
    pub fn encode(&self) -> Term<i64> {
        Term::from_ast(self.ast().clone())
    }
}
