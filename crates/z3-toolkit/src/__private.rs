#[doc(hidden)]
pub use crate::term::{pair, unpair};
use crate::{Encodable, IntoTerm, Map, Ordered, Prop, Q, Set, Shape, Sort, Symbolic, Term};
#[doc(hidden)]
pub use z3_toolkit_derive::{__constraints, __prop};

// ========================================

pub trait ToSym {
    fn __sym(&self) -> Self;
}

impl<T: Clone> ToSym for T {
    fn __sym(&self) -> Self {
        self.clone()
    }
}

// ========================================

pub trait __Eq<R> {
    type Output;
    fn __eq(&self, rhs: &R) -> Self::Output;
}

pub trait __Ord<R> {
    type Output;
    fn __lt(&self, rhs: &R) -> Self::Output;
    fn __le(&self, rhs: &R) -> Self::Output;
}

impl<T: PartialEq> __Eq<T> for T {
    type Output = bool;
    fn __eq(&self, rhs: &T) -> bool {
        self == rhs
    }
}
impl<T: PartialOrd> __Ord<T> for T {
    type Output = bool;
    fn __lt(&self, rhs: &T) -> bool {
        self < rhs
    }
    fn __le(&self, rhs: &T) -> bool {
        self <= rhs
    }
}

impl<T: Sort, R: IntoTerm<T> + Clone> __Eq<R> for Term<T> {
    type Output = Prop;
    fn __eq(&self, rhs: &R) -> Prop {
        self.eq(rhs.clone())
    }
}
impl<T: Ordered, R: IntoTerm<T> + Clone> __Ord<R> for Term<T> {
    type Output = Prop;
    fn __lt(&self, rhs: &R) -> Prop {
        self.lt(rhs.clone())
    }
    fn __le(&self, rhs: &R) -> Prop {
        self.le(rhs.clone())
    }
}

impl<E: Encodable> __Eq<Term<E>> for E {
    type Output = Prop;
    fn __eq(&self, rhs: &Term<E>) -> Prop {
        rhs.eq(*self)
    }
}
impl<E: Encodable> __Ord<Term<E>> for E {
    type Output = Prop;
    fn __lt(&self, rhs: &Term<E>) -> Prop {
        rhs.gt(*self)
    }
    fn __le(&self, rhs: &Term<E>) -> Prop {
        rhs.ge(*self)
    }
}

impl __Eq<Prop> for Prop {
    type Output = Prop;
    fn __eq(&self, rhs: &Prop) -> Prop {
        self.iff(rhs)
    }
}
impl __Eq<bool> for Prop {
    type Output = Prop;
    fn __eq(&self, rhs: &bool) -> Prop {
        self.iff(*rhs)
    }
}
impl __Eq<Prop> for bool {
    type Output = Prop;
    fn __eq(&self, rhs: &Prop) -> Prop {
        rhs.iff(*self)
    }
}

impl<K: Shape + Ord, V: Symbolic> __Eq<Map<K, V>> for Map<K, V> {
    type Output = Prop;
    fn __eq(&self, rhs: &Map<K, V>) -> Prop {
        self.sym_eq(rhs)
    }
}

impl<T: Shape + Ord> __Eq<Set<T>> for Set<T> {
    type Output = Prop;
    fn __eq(&self, rhs: &Set<T>) -> Prop {
        self.sym_eq(rhs)
    }
}

/// Comparisons with a host value on the left (`5 <= x`).
macro_rules! host_lhs {
    ($($host:ty => $sort:ty),*) => {
        $(
            impl __Eq<Term<$sort>> for $host {
                type Output = Prop;
                fn __eq(&self, rhs: &Term<$sort>) -> Prop {
                    rhs.eq(*self)
                }
            }
        )*
    };
}
host_lhs!(i64 => i64, i64 => Q, Q => Q, bool => bool);

macro_rules! host_lhs_ord {
    ($($host:ty => $sort:ty),*) => {
        $(
            impl __Ord<Term<$sort>> for $host {
                type Output = Prop;
                fn __lt(&self, rhs: &Term<$sort>) -> Prop {
                    rhs.gt(*self)
                }
                fn __le(&self, rhs: &Term<$sort>) -> Prop {
                    rhs.ge(*self)
                }
            }
        )*
    };
}
host_lhs_ord!(i64 => i64, i64 => Q, Q => Q);

// ========================================
pub fn __prop(value: impl Into<Prop>) -> Prop {
    value.into()
}
