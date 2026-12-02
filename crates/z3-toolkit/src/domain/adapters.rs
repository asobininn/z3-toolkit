use std::{fmt::Debug, marker::PhantomData, rc::Rc};

use crate::{Domain, Encodable, Ordered, Prop, Shape, Sym, Symbolic, domain::Finite};

/// A domain given by its elements S
/// x ∈ S ⟺ ⋁_{e ∈ S} x = e
pub struct Elems<T> {
    elems: Rc<[T]>,
}

impl<T> Clone for Elems<T> {
    fn clone(&self) -> Self {
        Self {
            elems: Rc::clone(&self.elems),
        }
    }
}

impl<T: Debug> Debug for Elems<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.elems.iter()).finish()
    }
}

impl<T: Shape> Elems<T> {
    pub fn new(elems: impl IntoIterator<Item = T>) -> Elems<T> {
        Self::from_vec(elems.into_iter().fold(Vec::new(), |mut unique, e| {
            if !unique.contains(&e) {
                unique.push(e);
            }
            unique
        }))
    }

    pub(crate) fn from_vec(elems: Vec<T>) -> Elems<T> {
        Self {
            elems: elems.into(),
        }
    }

    pub fn as_slice(&self) -> &[T] {
        &self.elems
    }
}

impl<T: Shape> Domain for Elems<T> {
    type Elem = T;
    fn contains(&self, x: &Sym<Self::Elem>) -> Prop {
        T::contains_elems(x, &self.elems)
    }
}
impl<T: Shape> Finite for Elems<T> {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        self.elems.iter().cloned()
    }
}

/// The integer interval [lo, hi]:
/// x ∈ [lo, hi] ⇔ lo ≤ x ≤ hi (⊥ when lo > hi)
#[derive(Debug, Clone, Copy)]
pub struct Interval {
    pub lo: i64,
    pub hi: i64,
}

impl Domain for Interval {
    type Elem = i64;
    fn contains(&self, x: &Sym<Self::Elem>) -> Prop {
        if self.lo > self.hi {
            return Prop::from(false);
        }
        x.ge(self.lo) & x.le(self.hi)
    }
}
impl Finite for Interval {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        self.lo..=self.hi
    }
}

/// All values of a closed type (⊤ when 0 ≤ x < n)
pub struct All<E>(PhantomData<E>);

impl<E> All<E> {
    pub fn new() -> All<E> {
        Self(PhantomData)
    }
}
impl<E> Default for All<E> {
    fn default() -> Self {
        Self::new()
    }
}
impl<E> Clone for All<E> {
    fn clone(&self) -> Self {
        Self::new()
    }
}

impl<E: Encodable> Domain for All<E> {
    type Elem = E;
    fn contains(&self, _x: &Sym<Self::Elem>) -> Prop {
        Prop::from(true)
    }
}
impl<E: Encodable> Finite for All<E> {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        let all = E::all_values().unwrap_or_else(|| {
            panic!(
                "{} is a numbered type (the number of elements is not determined by the type).",
                std::any::type_name::<E>()
            )
        });
        all.into_iter()
    }
}

/// Product:
/// (x, y) ∈ D × E ⇔ x ∈ D ∧ y ∈ E
#[derive(Clone)]
pub struct Product<D, E> {
    pub(crate) lhs: D,
    pub(crate) rhs: E,
}

impl<D: Domain, E: Domain> Domain for Product<D, E> {
    type Elem = (D::Elem, E::Elem);
    fn contains(&self, (x, y): &Sym<Self::Elem>) -> Prop {
        self.lhs.contains(x) & self.rhs.contains(y)
    }
}
impl<D: Finite, E: Finite> Finite for Product<D, E> {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        let rhs: Vec<E::Elem> = self.rhs.elems().collect();
        self.lhs
            .elems()
            .flat_map(move |x| rhs.clone().into_iter().map(move |y| (x.clone(), y)))
    }
}

/// Off-diagonal pairs:
/// (x, y) ∈ offDiag(D) ⇔ x ∈ D ∧ y ∈ D ∧ x ≠ y
#[derive(Clone)]
pub struct OffDiag<D> {
    pub(crate) base: D,
}
impl<D: Domain> Domain for OffDiag<D> {
    type Elem = (D::Elem, D::Elem);
    fn contains(&self, (x, y): &Sym<Self::Elem>) -> Prop {
        self.base.contains(x) & self.base.contains(y) & !x.sym_eq(y)
    }
}
impl<D: Finite> Finite for OffDiag<D> {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        let all: Vec<D::Elem> = self.base.elems().collect();
        all.iter()
            .flat_map(|i| {
                all.iter()
                    .filter(move |j| *j != i)
                    .map(move |j| (i.clone(), j.clone()))
            })
            .collect::<Vec<_>>()
            .into_iter()
    }
}

/// Injective tuples (Fin N ↪ D):
/// ⋀ᵢ xᵢ ∈ D ∧ ⋀_{i<j} xᵢ ≠ xⱼ.
#[derive(Clone)]
pub struct Distinct<D, const N: usize> {
    pub(crate) base: D,
}

/// Power: \vec{x} ∈ Dᴺ ⇔ ⋀ᵢ xᵢ ∈ D
#[derive(Clone)]
pub struct Power<D, const N: usize> {
    pub(crate) base: D,
}

/// Strictly increasing tuples:
/// ⋀ᵢ xᵢ ∈ D ∧ x₁ < x₂ < ... < xₙ
#[derive(Clone)]
pub struct Increasing<D, const N: usize> {
    pub(crate) base: D,
}

fn each_in<D: Domain>(base: &D, xs: &[Sym<D::Elem>]) -> Prop {
    Prop::all(xs.iter().map(|x| base.contains(x)))
}

impl<D: Domain, const N: usize> Domain for Distinct<D, N> {
    type Elem = [D::Elem; N];
    fn contains(&self, xs: &Sym<Self::Elem>) -> Prop {
        each_in(&self.base, xs)
    }
}
impl<D: Domain, const N: usize> Domain for Power<D, N> {
    type Elem = [D::Elem; N];
    fn contains(&self, xs: &Sym<Self::Elem>) -> Prop {
        each_in(&self.base, xs)
    }
}
impl<T: Ordered + PartialEq, D: Domain<Elem = T>, const N: usize> Domain for Increasing<D, N> {
    type Elem = [D::Elem; N];
    fn contains(&self, xs: &Sym<Self::Elem>) -> Prop {
        each_in(&self.base, xs) & Prop::all(xs.windows(2).map(|x| x[0].lt(&x[1])))
    }
}
