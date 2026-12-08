use std::{array::from_fn, fmt::Debug, marker::PhantomData, rc::Rc};

use crate::{
    Domain, Encodable, Ordered, Prop, Shape, Sym, Symbolic,
    domain::{Finite, listing_by_elems},
};

/// x ∈ S ⇔ ⋁_{e ∈ S} x = ↑e
///
/// A domain given by its elements, without duplicates.
///
/// 要素で与えるドメイン。重複はない。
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
    /// {e₁, ..., eₙ}, deduplicated in first-seen order
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::Elems;
    /// assert_eq!(Elems::new([3, 1, 3]).as_slice(), [3, 1]);
    /// ```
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
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        listing_by_elems(self)
    }
}
impl<T: Shape> Finite for Elems<T> {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        self.elems.iter().cloned()
    }
}

/// x ∈ [lo, hi] ⇔ lo ≤ x ≤ hi, where [lo, hi] = ∅ if lo > hi
///
/// Made by `lo..=hi` or `lo..hi`.
///
/// `lo..=hi` か `lo..hi` から作る。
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
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        listing_by_elems(self)
    }
}
impl Finite for Interval {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        self.lo..=self.hi
    }
}

/// x ∈ All ⇔ ⊤, since 0 ≤ x < n is intrinsic
///
/// All values of a closed type; made by [`AllDomain::all`](crate::AllDomain::all).
///
/// 閉じた型の全ての値。[`AllDomain::all`](crate::AllDomain::all) から作る。
///
/// ## Panics
/// Enumerating an open type.
///
/// 開いた型の要素を列挙したとき。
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
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        E::all_values()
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

/// (x, y) ∈ D × E ⇔ x ∈ D ∧ y ∈ E
///
/// Made by [`Dom::product`](crate::Dom::product).
///
/// [`Dom::product`](crate::Dom::product) から作る。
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

    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        Some((self.lhs.listing()?, self.rhs.listing()?))
    }
}
impl<D: Finite, E: Finite> Finite for Product<D, E> {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        let rhs: Vec<E::Elem> = self.rhs.elems().collect();
        self.lhs
            .elems()
            .flat_map(move |x| rhs.clone().into_iter().map(move |y| (x.clone(), y)))
    }
    fn columns(&self) -> <Self::Elem as Shape>::Columns {
        (self.lhs.columns(), self.rhs.columns())
    }
}

/// (x, y) ∈ offDiag(D) ⇔ x ∈ D ∧ y ∈ D ∧ x ≠ y
///
/// Made by [`Dom::off_diag`](crate::Dom::off_diag).
///
/// [`Dom::off_diag`](crate::Dom::off_diag) から作る。
#[derive(Clone)]
pub struct OffDiag<D> {
    pub(crate) base: D,
}
impl<D: Domain> Domain for OffDiag<D> {
    type Elem = (D::Elem, D::Elem);
    fn contains(&self, (x, y): &Sym<Self::Elem>) -> Prop {
        self.base.contains(x) & self.base.contains(y) & !x.sym_eq(y)
    }
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        let column = self.base.listing()?;
        Some((column.clone(), column))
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
    fn columns(&self) -> <Self::Elem as Shape>::Columns {
        (self.base.columns(), self.base.columns())
    }
}

/// x ∈ Distinct(D) ⇔ ⋀ᵢ xᵢ ∈ D ∧ ⋀_{i<j} xᵢ ≠ xⱼ, i.e. Fin N ↪ D
///
/// Made by [`Dom::distinct`](crate::Dom::distinct).
///
/// [`Dom::distinct`](crate::Dom::distinct) から作る。
#[derive(Clone)]
pub struct Distinct<D, const N: usize> {
    pub(crate) base: D,
}

/// x ∈ Dᴺ ⇔ ⋀ᵢ xᵢ ∈ D
///
/// Made by [`Dom::power`](crate::Dom::power).
///
/// [`Dom::power`](crate::Dom::power) から作る。
#[derive(Clone)]
pub struct Power<D, const N: usize> {
    pub(crate) base: D,
}

/// x ∈ Increasing(D) ⇔ ⋀ᵢ xᵢ ∈ D ∧ x₁ < x₂ < ... < xₙ
///
/// Made by [`Dom::increasing`](crate::Dom::increasing).
///
/// [`Dom::increasing`](crate::Dom::increasing) から作る。
#[derive(Clone)]
pub struct Increasing<D, const N: usize> {
    pub(crate) base: D,
}

/// ⋀ᵢ xᵢ ∈ D
fn each_in<D: Domain>(base: &D, xs: &[Sym<D::Elem>]) -> Prop {
    Prop::all(xs.iter().map(|x| base.contains(x)))
}

/// [listing(D); N]
fn each_listing<D: Domain, const N: usize>(base: &D) -> Option<[<D::Elem as Shape>::Columns; N]> {
    let column = base.listing()?;
    Some(from_fn(|_| column.clone()))
}

impl<D: Domain, const N: usize> Domain for Power<D, N> {
    type Elem = [D::Elem; N];
    fn contains(&self, xs: &Sym<Self::Elem>) -> Prop {
        each_in(&self.base, xs)
    }
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        each_listing(&self.base)
    }
}
impl<D: Domain, const N: usize> Domain for Distinct<D, N> {
    type Elem = [D::Elem; N];
    fn contains(&self, xs: &Sym<Self::Elem>) -> Prop {
        each_in(&self.base, xs) & D::Elem::all_different(xs)
    }
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        each_listing(&self.base)
    }
}
impl<T: Ordered + PartialEq, D: Domain<Elem = T>, const N: usize> Domain for Increasing<D, N> {
    type Elem = [T; N];
    fn contains(&self, xs: &Sym<Self::Elem>) -> Prop {
        each_in(&self.base, xs) & Prop::all(xs.windows(2).map(|x| x[0].lt(&x[1])))
    }
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        each_listing(&self.base)
    }
}

macro_rules! seq_finite {
    ($Ty:ident, $bound:path, $order:expr, $keep:expr) => {
        impl<D: Finite, const N: usize> Finite for $Ty<D, N>
        where
            $Ty<D, N>: Domain<Elem = [D::Elem; N]>,
            D::Elem: $bound,
        {
            fn elems(&self) -> impl Iterator<Item = Self::Elem> {
                let mut all: Vec<D::Elem> = self.base.elems().collect();
                $order(&mut all);
                index_seqs(all.len(), N, $keep)
                    .into_iter()
                    .map(move |ix| from_fn(|i| all[ix[i]].clone()))
            }
            fn columns(&self) -> [<D::Elem as Shape>::Columns; N] {
                let column = self.base.columns();
                from_fn(|_| column.clone())
            }
        }
    };
}
seq_finite!(Power, Shape, keep_order, |_: &[usize]| true);
seq_finite!(Distinct, Shape, keep_order, |ix: &[usize]| !ix
    [..ix.len() - 1]
    .contains(ix.last().unwrap()));
seq_finite!(
    Increasing,
    Ordered,
    |all: &mut Vec<D::Elem>| all.sort_by(<D::Elem as Ordered>::host_cmp),
    |ix: &[usize]| ix.len() < 2 || ix[ix.len() - 2] < ix[ix.len() - 1]
);

fn keep_order<T>(_: &mut Vec<T>) {}

/// {ix ∈ {0, ..., len − 1}ⁿ | every prefix of ix satisfies keep}
///
/// Prunes by prefix. / 接頭辞で枝刈りする。
///
/// ```text
/// index_seqs(2, 2, ⊤) = [[0, 0], [0, 1], [1, 0], [1, 1]]
/// ```
fn index_seqs(len: usize, n: usize, keep: impl Fn(&[usize]) -> bool) -> Vec<Vec<usize>> {
    (0..n).fold(vec![Vec::new()], |out, _| {
        out.into_iter()
            .flat_map(|prefix| {
                (0..len).map(move |i| {
                    let mut next = prefix.clone();
                    next.push(i);
                    next
                })
            })
            .filter(|ix| keep(ix))
            .collect()
    })
}
