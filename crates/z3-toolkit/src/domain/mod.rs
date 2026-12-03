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

/// A set with a membership predicate x ∈ D
pub trait Domain {
    type Elem: Shape;

    fn contains(&self, x: &Sym<Self::Elem>) -> Prop;
}

/// A domain with an explicit finite enumeration
pub trait Finite: Domain {
    fn elems(&self) -> impl Iterator<Item = Self::Elem>;

    fn columns(&self) -> <Self::Elem as Shape>::Columns {
        Self::Elem::columns(&self.elems().collect::<Vec<_>>())
    }

    #[doc(hidden)]
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        Some(self.columns())
    }
}

/// Default membership for finite domains
/// x ∈ D ⟺ ⋁_{e ∈ D} x = e
pub fn contains_by_elems<D: Finite + ?Sized>(domain: &D, x: &Sym<D::Elem>) -> Prop {
    D::Elem::contains_elems(x, &domain.elems().collect::<Vec<_>>())
}

/// Domains that can mint variables
#[doc(hidden)]
pub trait Declare: Domain {
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns>;
}

impl<D: Finite> Declare for D {
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        Finite::listing(self)
    }
}
impl Declare for Int {
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        None
    }
}
impl Declare for Nat {
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        None
    }
}
impl Declare for Rat {
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        None
    }
}

pub trait IntoDomain {
    type Domain: Domain;

    fn domain(self) -> Self::Domain;
}

/// The domain of all values of a closed type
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
}

/// The naturals ℕ = {x ∈ ℤ | x ≥ 0}
#[derive(Debug, Clone, Copy)]
pub struct Nat;
impl Domain for Nat {
    type Elem = i64;
    fn contains(&self, x: &Sym<Self::Elem>) -> Prop {
        x.ge(0)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rat;
impl Domain for Rat {
    type Elem = Q;
    fn contains(&self, _: &Sym<Self::Elem>) -> Prop {
        Prop::from(true)
    }
}

/// The booleans {false, true}
#[derive(Debug, Clone, Copy)]
pub struct Bool;
impl Domain for Bool {
    type Elem = bool;
    fn contains(&self, _: &Sym<Self::Elem>) -> Prop {
        Prop::from(true)
    }
}
impl Finite for Bool {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        [false, true].into_iter()
    }
}

pub(crate) fn split_names(spec: &str) -> Vec<&str> {
    let names: Vec<&str> = spec.split_whitespace().collect();
    assert!(!names.is_empty(), "Variables need names.");
    names
}

pub(crate) fn single_name(spec: &str) -> &str {
    let names = split_names(spec);
    assert!(names.len() == 1, "One name: {spec:?}");
    names[0]
}

pub(crate) fn auto_names(base: &str, arith: usize) -> Vec<String> {
    if arith == 1 {
        vec![base.to_string()]
    } else {
        (0..arith).map(|i| format!("{base}.{i}")).collect()
    }
}
