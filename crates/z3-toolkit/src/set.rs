use std::{
    collections::BTreeSet,
    fmt::Debug,
    ops::{BitAnd, BitOr, BitXor, Not, Sub},
};

use z3::ast::{Bool, Dynamic};

use crate::{
    Finite, IntoDomain, Map, Prop, Shape, Sort, Symbolic, Term, TermError, domain::Candidates,
};

/// S ⊆ U, by χ_S: U → 𝔹
///
/// A symbolic subset of a finite universe U.
///
/// 有限の全体集合 U の記号的な部分集合。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let s = (1..=3).domain().fresh_set("s");
/// let p = s.contains(&1) & s.contains(&3);
/// assert!(valid(&p, &s.len().ge(2)).holds());
/// ```
#[derive(Clone)]
pub struct Set<T> {
    map: Map<T, Term<bool>>,
}

impl<T: Debug> Debug for Set<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&self.map, f)
    }
}

impl<T: Shape + Ord> Set<T> {
    pub(crate) fn from_parts(keys: Vec<T>, hits: Vec<Term<bool>>) -> Set<T> {
        Self {
            map: Map::from_parts(keys, hits),
        }
    }

    /// U
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator {
        self.map.keys()
    }

    /// χ_S
    pub fn as_map(&self) -> &Map<T, Term<bool>> {
        &self.map
    }

    /// k ∈ S, where k ∉ U ⇒ ⊥
    pub fn contains(&self, key: &T) -> Prop {
        match self.map.get(key) {
            Some(hit) => hit.clone().into(),
            None => Prop::from(false),
        }
    }

    /// |S| = Σ_{k ∈ U} ite(χ_S(k), 1, 0)
    pub fn len(&self) -> Term<i64> {
        let ones = self
            .as_map()
            .values()
            .map(|hit| Prop::from(hit.clone()).ite(1, 0));
        ones.reduce(|acc, x| acc + x)
            .unwrap_or_else(|| Term::lit(0))
    }

    pub fn is_empty(&self) -> Prop {
        Prop::all(self.map.values().map(|hit| !hit.clone()))
    }

    /// S ⊆ T ⇔ ⋀_{k ∈ U} χ_S(k) → χ_T(k)
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let d = (1..=3).domain();
    /// let (s, t) = (d.fresh_set("s"), d.fresh_set("t"));
    /// assert!(valid(&Prop::from(true), &(s.clone() & t).is_subset(&s)).holds());
    /// ```
    ///
    /// ## Panics
    /// If the universes differ. / 全体集合が違うとき。
    pub fn is_subset(&self, other: &Set<T>) -> Prop {
        self.map.same_keys(&other.map);
        let pairs = self.map.values().zip(other.map.values());
        Prop::all(pairs.map(|(lhs, rhs)| Prop::from(lhs.clone()).implies(rhs.clone())))
    }

    fn zip_with(&self, other: &Set<T>, f: impl Fn(&Bool, &Bool) -> Bool) -> Self {
        Self {
            map: self.map.zip_with(&other.map, |lhs, rhs| {
                Term::from_ast(f(lhs.ast(), rhs.ast()))
            }),
        }
    }
}

impl<T: Sort + Ord> Set<T> {
    /// t ∈ S, assuming t ∈ U
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let s = (1..=3).domain().fresh_set("s");
    /// let t = (1..=3).domain().fresh("t");
    /// assert!(valid(&(t.eq(2) & s.contains(&2)), &s.contains_term(&t)).holds());
    /// ```
    pub fn contains_term(&self, x: &Term<T>) -> Prop {
        self.map.at(x).into()
    }
}

macro_rules! set_op {
    ($Trait:ident, $method:ident, |$lhs:ident, $rhs:ident| $both:expr) => {
        impl<T: Shape + Ord> $Trait for Set<T> {
            type Output = Set<T>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.zip_with(&rhs, |$lhs, $rhs| $both)
            }
        }
    };
}
set_op!(BitOr, bitor, |lhs, rhs| Bool::or(&[lhs, rhs]));
set_op!(BitAnd, bitand, |lhs, rhs| Bool::and(&[lhs, rhs]));
set_op!(Sub, sub, |lhs, rhs| Bool::and(&[
    lhs.clone(),
    Bool::not(rhs)
]));
set_op!(BitXor, bitxor, |lhs, rhs| lhs.xor(rhs));

/// The complement within the universe U the set was made from, not the whole type.
///
/// 作った元の全体集合 U の中での補集合。型全体ではない。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let s = (1..=3).domain().fresh_set("s");
/// assert!(equiv(&(s.clone() | !s).len(), &Term::lit(3)).holds()); // S ∪ ¬S = U
/// ```
impl<T: Shape + Ord> Not for Set<T> {
    type Output = Set<T>;
    fn not(self) -> Self::Output {
        Set {
            map: self
                .map
                .map_vals(|_, hit| Term::from_ast(Bool::not(hit.ast()))),
        }
    }
}

impl<T: Shape + Ord, R: IntoDomain> BitAnd<R> for Set<T>
where
    R::Domain: Finite<Elem = T>,
{
    type Output = Set<T>;
    fn bitand(self, rhs: R) -> Self::Output {
        let rhs: Vec<T> = rhs.domain().elems().collect();
        Set {
            map: self.map.map_vals(|k, hit| {
                if rhs.contains(k) {
                    hit.clone()
                } else {
                    Term::lit(false)
                }
            }),
        }
    }
}
impl<T: Shape + Ord> Symbolic for Set<T> {
    type Value = BTreeSet<T>;
    fn ite(cond: &Bool, on_true: &Self, on_false: &Self) -> Self {
        Self {
            map: Map::ite(cond, &on_true.map, &on_false.map),
        }
    }
    fn sym_eq(&self, rhs: &Self) -> Prop {
        self.map.sym_eq(&rhs.map)
    }
    fn read(&self, model: &z3::Model) -> Result<Self::Value, TermError> {
        let pairs = self.map.read(model)?;
        Ok(pairs
            .into_iter()
            .filter(|(_, hit)| *hit)
            .map(|(k, _)| k)
            .collect())
    }
    fn atoms(&self, out: &mut Vec<Dynamic>) {
        self.map.atoms(out);
    }
}
impl<T: Shape + Ord> Candidates for Set<T> {
    type Elem = T;
    fn candidates(&self) -> Vec<(Self::Elem, Option<Prop>)> {
        self.map
            .iter()
            .map(|(k, hit)| (k.clone(), Some(hit.clone().into())))
            .collect()
    }
}
