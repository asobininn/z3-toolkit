use std::{
    fmt::Debug,
    ops::{BitAnd, BitOr, BitXor, Sub},
};

use crate::{
    Prop, Shape, Sym,
    domain::{
        Distinct, Domain, Elems, Finite, Increasing, IntoDomain, OffDiag, Power, Product,
        auto_names, single_name, split_names,
    },
};

#[derive(Clone)]
pub struct Dom<D>(D);

impl<D: Finite> Debug for Dom<D> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.0.elems()).finish()
    }
}

impl<D: Domain> Dom<D> {
    pub fn new(domain: D) -> Dom<D> {
        Self(domain)
    }

    pub fn inner(&self) -> &D {
        &self.0
    }
}

impl<D: Domain> Domain for Dom<D> {
    type Elem = D::Elem;
    fn contains(&self, x: &Sym<Self::Elem>) -> Prop {
        self.0.contains(x)
    }
}

impl<D: Finite> Finite for Dom<D> {
    fn elems(&self) -> impl Iterator<Item = Self::Elem> {
        self.0.elems()
    }
    fn columns(&self) -> <Self::Elem as Shape>::Columns {
        self.0.columns()
    }
}

impl<D: Domain + Clone> IntoDomain for &D {
    type Domain = Dom<D>;
    fn domain(self) -> Self::Domain {
        Dom::new(self.clone())
    }
}

impl<D: Finite> Dom<D> {
    pub fn fresh(&self, names: &str) -> Sym<D::Elem> {
        let names = split_names(names);
        let arity = D::Elem::arity();
        assert!(
            names.len() == arity,
            "The number of names {} does not match the number of variables {arity}: {names:?}",
            names.len()
        );
        self.fresh_with(&names, &self.0.columns())
    }

    pub fn fresh_n(&self, name: &str, n: usize) -> Vec<Sym<D::Elem>> {
        let name = single_name(name);
        let columns = self.0.columns();
        (0..n)
            .map(|i| {
                let names = auto_names(&format!("{name}{i}"), D::Elem::arity());
                self.fresh_with(
                    &names.iter().map(String::as_str).collect::<Vec<_>>(),
                    &columns,
                )
            })
            .collect()
    }

    fn fresh_with(&self, names: &[&str], columns: &<D::Elem as Shape>::Columns) -> Sym<D::Elem> {
        let sym = D::Elem::new_sym(names);
        let membership = self.0.contains(&sym);
        D::Elem::declare(&sym, membership.ast(), columns);
        sym
    }
}

impl<D: Finite + Clone> Dom<D> {
    pub fn len(&self) -> usize {
        self.0.elems().count()
    }

    pub fn is_empty(&self) -> bool {
        self.0.elems().next().is_none()
    }

    pub fn iter(&self) -> impl Iterator<Item = D::Elem> + '_ {
        self.0.elems()
    }

    pub fn filter(&self, pred: impl Fn(&D::Elem) -> bool) -> Dom<Elems<D::Elem>> {
        Dom(Elems::from_vec(self.iter().filter(|e| pred(e)).collect()))
    }

    /// Image under a known function:
    /// f[D] = {f(x) | x ∈ D}
    pub fn map<U: Shape>(&self, f: impl Fn(D::Elem) -> U) -> Dom<Elems<U>> {
        Dom(Elems::new(self.iter().map(f)))
    }

    /// D × E
    pub fn product<R: IntoDomain>(&self, other: R) -> Dom<Product<D, R::Domain>>
    where
        R::Domain: Finite,
    {
        Dom(Product {
            lhs: self.0.clone(),
            rhs: other.domain(),
        })
    }

    /// Dependent product:
    /// Σ_{i ∈ D} E(i) = {(i, j) | i ∈ D, j ∈ E(i)}
    pub fn sigma<R: IntoDomain>(
        &self,
        f: impl Fn(&D::Elem) -> R,
    ) -> Dom<Elems<(D::Elem, <R::Domain as Domain>::Elem)>>
    where
        R::Domain: Finite,
    {
        let pairs = self.iter().flat_map(|i| {
            let inner: Vec<_> = f(&i).domain().elems().collect();
            inner.into_iter().map(move |j| (i.clone(), j))
        });
        Dom(Elems::from_vec(pairs.collect()))
    }

    pub fn power<const N: usize>(&self) -> Dom<Power<D, N>> {
        Dom(Power {
            base: self.0.clone(),
        })
    }

    pub fn distinct<const N: usize>(&self) -> Dom<Distinct<D, N>> {
        Dom(Distinct {
            base: self.0.clone(),
        })
    }

    pub fn increasing<const N: usize>(&self) -> Dom<Increasing<D, N>> {
        Dom(Increasing {
            base: self.0.clone(),
        })
    }

    // Pairs where i ≠ j.
    pub fn off_diag(&self) -> Dom<OffDiag<D>> {
        Dom(OffDiag {
            base: self.0.clone(),
        })
    }

    pub fn step_by(&self, step: usize) -> Dom<Elems<D::Elem>> {
        Dom(Elems::from_vec(self.iter().step_by(step).collect()))
    }
}

/// Set operations
macro_rules! set_op {
    ($Trait:ident, $method:ident, |$lhs:ident, $rhs:ident, $e:ident| $keep:expr, $both:expr) => {
        impl<D: Finite + Clone, R: IntoDomain> $Trait<R> for Dom<D>
        where
            R::Domain: Finite<Elem = D::Elem>,
        {
            type Output = Dom<Elems<D::Elem>>;
            fn $method(self, rhs: R) -> Dom<Elems<D::Elem>> {
                let $lhs: Vec<D::Elem> = self.iter().collect();
                let $rhs: Vec<D::Elem> = rhs.domain().elems().collect();
                let mut out: Vec<D::Elem> = $lhs.iter().filter(|$e| $keep).cloned().collect();
                if $both {
                    out.extend($rhs.iter().filter(|e| !$lhs.contains(e)).cloned());
                }
                Dom(Elems::new(out))
            }
        }
    };
}
set_op!(BitOr, bitor, |lhs, rhs, _e| true, true);
set_op!(BitAnd, bitand, |lhs, rhs, e| rhs.contains(e), false);
set_op!(Sub, sub, |lhs, rhs, e| !rhs.contains(e), false);
set_op!(BitXor, bitxor, |lhs, rhs, e| !rhs.contains(e), true);

impl<T: Shape> FromIterator<T> for Dom<Elems<T>> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Dom::new(Elems::new(iter))
    }
}
