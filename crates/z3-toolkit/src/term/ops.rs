use std::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Sub};

use z3::ast::Bool;

use crate::{
    Term,
    term::num::{Arith, Q},
};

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

pub trait Join<R: Arith>: Arith {
    type Out: Arith;
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out>;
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

pub trait ToQ: Arith {
    fn to_q(term: Term<Self>) -> Term<Q>;
}

impl ToQ for i64 {
    fn to_q(term: Term<Self>) -> Term<Q> {
        term.to_q()
    }
}
impl ToQ for Q {
    fn to_q(term: Term<Self>) -> Term<Q> {
        term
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

impl<L: ToQ, R: Operand> Div<R> for Term<L>
where
    R::Sort: ToQ,
{
    type Output = Term<Q>;

    fn div(self, rhs: R) -> Self::Output {
        let lhs = L::to_q(self);
        let rhs = R::Sort::to_q(rhs.operand());
        Term::from_ast(lhs.ast().div(rhs.ast()))
    }
}

impl<S: ToQ> Div<Term<S>> for i64 {
    type Output = Term<Q>;

    fn div(self, rhs: Term<S>) -> Self::Output {
        Term::<i64>::lit(self) / rhs
    }
}

impl<S: ToQ> Div<Term<S>> for Q {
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
