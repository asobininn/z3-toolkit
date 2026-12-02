use std::{fmt::Debug, marker::PhantomData, rc::Rc};

use crate::{Domain, Encodable, Prop, Shape, Sym, domain::Finite};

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
