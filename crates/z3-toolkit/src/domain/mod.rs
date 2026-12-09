mod adapters;
mod consume;
mod dom;
mod impls;

use crate::{Encodable, Prop, Q, Shape, Sym};

pub use adapters::{All, Distinct, Elems, Increasing, Interval, OffDiag, Power, Product};
pub use consume::Quantify;
#[allow(unused)]
pub(crate) use consume::sealed::Candidates;
pub use dom::Dom;

/// x ∈ D
///
/// A set with a membership predicate.
///
/// 所属の述語を持つ集合。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// let d = (1..=3).domain();
/// assert!(valid(&d.contains(&x), &x.le(3)).holds());
/// ```
pub trait Domain {
    type Elem: Shape;

    /// x ∈ D
    fn contains(&self, x: &Sym<Self::Elem>) -> Prop;
    /// `Some(columns(D))` if finite, `None` if unbounded
    ///
    /// The candidates for a case split in `match`, per column.
    ///
    /// `match` で場合分けするときの候補（列ごと）。
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns>;
}

/// D = {e₁, ..., eₙ}
///
/// A domain with an explicit finite enumeration.
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let d = (1..=3).domain();
/// assert_eq!(d.elems().collect::<Vec<_>>(), [1, 2, 3]);
/// ```
pub trait Finite: Domain {
    /// e₁, ..., eₙ
    fn elems(&self) -> impl Iterator<Item = Self::Elem>;

    /// columns([e₁, ..., eₙ])
    fn columns(&self) -> <Self::Elem as Shape>::Columns {
        Self::Elem::columns(&self.elems().collect::<Vec<_>>())
    }
}

/// Default membership for finite domains
/// x ∈ D ⇔ ⋁_{e ∈ D} x = ↑e
///
/// The default `contains` for finite domains.
///
/// 有限ドメイン向けの既定の `contains`。
pub fn contains_by_elems<D: Finite + ?Sized>(domain: &D, x: &Sym<D::Elem>) -> Prop {
    D::Elem::contains_elems(x, &domain.elems().collect::<Vec<_>>())
}

/// listing(D) = Some(columns(D))
///
/// The default `listing` for finite domains.
///
/// 有限ドメイン向けの既定の `listing`。
pub fn listing_by_elems<D: Finite + ?Sized>(domain: &D) -> Option<<D::Elem as Shape>::Columns> {
    Some(domain.columns())
}

/// Values convertible into a domain.
///
/// ドメインに変換できる値。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// assert_eq!([2, 3, 5].domain().len(), 3);
/// ```
pub trait IntoDomain {
    type Domain: Domain;

    fn domain(self) -> Self::Domain;
}

/// all() = {decode(0), ..., decode(n − 1)}
///
/// The domain of all values of a closed type.
///
/// 閉じた型の全ての値からなるドメイン。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// #[derive(Debug, Clone, Copy, PartialEq, Eq, Encodable)]
/// enum Hand { Rock, Scissors, Paper }
///
/// assert_eq!(Hand::all().len(), 3);
/// ```
///
/// ## Panics
/// If the type is not surjective.
///
/// 型が全射でないとき。
pub trait AllDomain: Encodable {
    fn all() -> Dom<All<Self>> {
        assert!(
            Self::surjective(),
            "`{}` is not surjective, so its whole range cannot be stated; use a finite domain of its values",
            std::any::type_name::<Self>()
        );
        Dom::new(All::new())
    }
}
impl<E: Encodable> AllDomain for E {}

/// The integers ℤ
#[derive(Debug, Clone, Copy)]
pub struct Int;
impl Domain for Int {
    type Elem = i64;
    fn contains(&self, _: &Sym<Self::Elem>) -> Prop {
        Prop::from(true)
    }
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        None
    }
}

/// The naturals ℕ = {x ∈ ℤ | x ≥ 0}
#[derive(Debug, Clone, Copy)]
pub struct Nat;
impl Domain for Nat {
    type Elem = i64;
    fn contains(&self, x: &Sym<Self::Elem>) -> Prop {
        x.ge(0)
    }
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        None
    }
}

/// The rationals ℚ = {p / q | p, q ∈ ℤ, q ≠ 0}
#[derive(Debug, Clone, Copy)]
pub struct Rat;
impl Domain for Rat {
    type Elem = Q;
    fn contains(&self, _: &Sym<Self::Elem>) -> Prop {
        Prop::from(true)
    }
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        None
    }
}

/// The booleans 𝔹 = {false, true}
#[derive(Debug, Clone, Copy)]
pub struct Bool;
impl Domain for Bool {
    type Elem = bool;
    fn contains(&self, _: &Sym<Self::Elem>) -> Prop {
        Prop::from(true)
    }
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        listing_by_elems(self)
    }
}
impl Finite for Bool {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        [false, true].into_iter()
    }
}

/// Splits names at whitespace.
///
/// 名前を空白で分ける。
///
/// ```text
/// split_names("x  y") = ["x", "y"]
/// ```
///
/// ## Panics
/// If there is no name. / 名前が1つもないとき。
pub(crate) fn split_names(spec: &str) -> Vec<&str> {
    let names: Vec<&str> = spec.split_whitespace().collect();
    assert!(!names.is_empty(), "Variables need names.");
    names
}

/// Exactly one name.
///
/// 名前をちょうど1つ取る。
///
/// ```text
/// single_name(" s ") = "s"
/// ```
///
/// ## Panics
/// Unless there is exactly one name. / 名前がちょうど1つでないとき。
pub(crate) fn single_name(spec: &str) -> &str {
    let names = split_names(spec);
    assert!(names.len() == 1, "One name: {spec:?}");
    names[0]
}

/// One name per atom.
///
/// 原子ごとに1つの名前。
///
/// ```text
/// auto_names("p", 1) = ["p"],  auto_names("p", 2) = ["p.0", "p.1"]
/// ```
pub(crate) fn auto_names(base: &str, arith: usize) -> Vec<String> {
    if arith == 1 {
        vec![base.to_string()]
    } else {
        (0..arith).map(|i| format!("{base}.{i}")).collect()
    }
}
