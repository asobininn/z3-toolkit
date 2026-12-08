use std::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Sub};

use z3::ast::Bool;

use crate::{
    Term,
    term::num::{Arith, Q},
};

/// operand(v) = ↑v, operand(x) = x
///
/// Right-hand operands of arithmetic.
///
/// 算術の右の被演算子。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// assert!(valid(&x.eq(2), &(x.clone() + 1).eq(3)).holds());
/// ```
pub trait Operand {
    type Sort: Arith;
    fn operand(self) -> Term<Self::Sort>;
}

impl<T: Arith> Operand for Term<T> {
    type Sort = T;
    fn operand(self) -> Term<T> {
        self
    }
}
impl Operand for i64 {
    type Sort = i64;
    fn operand(self) -> Term<Self::Sort> {
        Term::lit(self)
    }
}
impl Operand for Q {
    type Sort = Q;
    fn operand(self) -> Term<Self::Sort> {
        Term::lit(self)
    }
}

/// ℤ ⊔ ℤ = ℤ, ℤ ⊔ ℚ = ℚ ⊔ ℤ = ℚ ⊔ ℚ = ℚ
///
/// The common sort of two operands.
///
/// 二つの被演算子の共通のソート。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// let y: Term<Q> = x.clone() + Q::new(1, 2);
/// assert!(valid(&x.eq(1), &y.eq(Q::new(3, 2))).holds());
/// ```
pub trait Join<R: Arith>: Arith {
    type Out: Arith;
    /// ℤ ↪ ℚ when needed
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out>;
    /// ℤ ↪ ℚ when needed
    fn lift_rhs(rhs: Term<R>) -> Term<Self::Out>;
}

impl Join<i64> for i64 {
    type Out = i64;
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out> {
        lhs
    }
    fn lift_rhs(rhs: Term<Self>) -> Term<Self::Out> {
        rhs
    }
}
impl Join<Q> for i64 {
    type Out = Q;
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out> {
        lhs.to_q()
    }
    fn lift_rhs(rhs: Term<Q>) -> Term<Self::Out> {
        rhs
    }
}
impl Join<i64> for Q {
    type Out = Q;
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out> {
        lhs
    }
    fn lift_rhs(rhs: Term<i64>) -> Term<Self::Out> {
        rhs.to_q()
    }
}
impl Join<Q> for Q {
    type Out = Q;
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out> {
        lhs
    }
    fn lift_rhs(rhs: Term<Q>) -> Term<Self::Out> {
        rhs
    }
}

macro_rules! arith_op {
    ($Trait:ident, $method:ident) => {
        impl<L: Arith, R: Operand> $Trait<R> for Term<L>
        where
            L: Join<R::Sort>,
        {
            type Output = Term<<L as Join<R::Sort>>::Out>;

            fn $method(self, rhs: R) -> Self::Output {
                let lhs = L::lift_lhs(self);
                let rhs = L::lift_rhs(rhs.operand());
                Term::from_ast(<L as Join<R::Sort>>::Out::$method(lhs.ast(), rhs.ast()))
            }
        }

        impl<S: Arith> $Trait<Term<S>> for i64
        where
            i64: Join<S>,
        {
            type Output = Term<<i64 as Join<S>>::Out>;

            fn $method(self, rhs: Term<S>) -> Self::Output {
                $Trait::$method(Term::lit(self), rhs)
            }
        }

        impl<S: Arith> $Trait<Term<S>> for Q
        where
            Q: Join<S>,
        {
            type Output = Term<<Q as Join<S>>::Out>;

            fn $method(self, rhs: Term<S>) -> Self::Output {
                $Trait::$method(Term::lit(self), rhs)
            }
        }
    };
}
arith_op!(Add, add);
arith_op!(Sub, sub);
arith_op!(Mul, mul);

/// x / y ∈ ℚ
///
/// Always rational, even for ℤ / ℤ; x / 0 is unspecified.
///
/// ℤ / ℤ でも結果は ℚ。x / 0 の値は決まらない。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// assert!(equiv(&(Term::lit(7) / 2), &Term::lit(Q::new(7, 2))).holds());
/// ```
impl<L, R: Operand> Div<R> for Term<L>
where
    L: Join<Q, Out = Q>,
    R::Sort: Join<Q, Out = Q>,
{
    type Output = Term<Q>;

    fn div(self, rhs: R) -> Self::Output {
        let lhs = L::lift_lhs(self);
        let rhs = <R::Sort as Join<Q>>::lift_lhs(rhs.operand());
        Term::from_ast(lhs.ast().div(rhs.ast()))
    }
}
impl<S: Join<Q, Out = Q>> Div<Term<S>> for i64 {
    type Output = Term<Q>;
    fn div(self, rhs: Term<S>) -> Self::Output {
        Term::<i64>::lit(self) / rhs
    }
}
impl<S: Join<Q, Out = Q>> Div<Term<S>> for Q {
    type Output = Term<Q>;
    fn div(self, rhs: Term<S>) -> Self::Output {
        Term::<Q>::lit(self) / rhs
    }
}

impl<R: Operand<Sort = i64>> Rem<R> for Term<i64> {
    type Output = Term<i64>;

    fn rem(self, rhs: R) -> Self::Output {
        Term::from_ast(self.ast().rem(rhs.operand().ast()))
    }
}
impl Rem<Term<i64>> for i64 {
    type Output = Term<i64>;

    fn rem(self, rhs: Term<i64>) -> Self::Output {
        Term::lit(self) % rhs
    }
}

impl<T: Arith> Neg for Term<T> {
    type Output = Term<T>;
    fn neg(self) -> Self::Output {
        Term::from_ast(T::neg(self.ast()))
    }
}

impl Not for Term<bool> {
    type Output = Term<bool>;

    fn not(self) -> Self::Output {
        Term::from_ast(Bool::not(self.ast()))
    }
}

macro_rules! bool_op {
    ($Trait:ident, $method:ident, |$lhs:ident, $rhs:ident| $body:expr) => {
        impl $Trait<Term<bool>> for Term<bool> {
            type Output = Term<bool>;

            fn $method(self, rhs: Term<bool>) -> Self::Output {
                let ($lhs, $rhs): (&Bool, &Bool) = (self.ast(), rhs.ast());
                Term::from_ast($body)
            }
        }
    };
}
bool_op!(BitAnd, bitand, |lhs, rhs| Bool::and(&[lhs, rhs]));
bool_op!(BitOr, bitor, |lhs, rhs| Bool::or(&[lhs, rhs]));
bool_op!(BitXor, bitxor, |lhs, rhs| lhs.xor(rhs));
