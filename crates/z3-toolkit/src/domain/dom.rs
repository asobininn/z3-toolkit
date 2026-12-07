use std::{
    fmt::Debug,
    ops::{BitAnd, BitOr, BitXor, Sub},
};

use crate::{
    Equiv, Map, Prop, Set, Shape, Sort, Sym, Term,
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
    fn listing(&self) -> Option<<Self::Elem as Shape>::Columns> {
        self.0.listing()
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

impl<D: Domain> IntoDomain for Dom<D> {
    type Domain = Dom<D>;
    fn domain(self) -> Self::Domain {
        self
    }
}

impl<D: Domain + Clone> IntoDomain for &D {
    type Domain = Dom<D>;
    fn domain(self) -> Self::Domain {
        Dom::new(self.clone())
    }
}

impl<D: Domain> Dom<D> {
    pub fn fresh(&self, names: &str) -> Sym<D::Elem> {
        let names = split_names(names);
        let arity = D::Elem::arity();
        assert!(
            names.len() == arity,
            "The number of names {} does not match the number of variables {arity}: {names:?}",
            names.len()
        );
        self.fresh_with(&names, self.0.listing().as_ref())
    }

    pub fn fresh_n(&self, name: &str, n: usize) -> Vec<Sym<D::Elem>> {
        let name = single_name(name);
        let listing = self.0.listing();
        (0..n)
            .map(|i| {
                let names = auto_names(&format!("{name}{i}"), D::Elem::arity());
                self.fresh_with(
                    &names.iter().map(String::as_str).collect::<Vec<_>>(),
                    listing.as_ref(),
                )
            })
            .collect()
    }

    fn fresh_with(
        &self,
        names: &[&str],
        columns: Option<&<D::Elem as Shape>::Columns>,
    ) -> Sym<D::Elem> {
        let sym = D::Elem::new_sym(names);
        let membership = self.0.contains(&sym);
        D::Elem::declare(&sym, membership.ast(), columns);
        sym
    }
}

impl<D: Finite> Dom<D> {
    pub fn fresh_set(&self, name: &str) -> Set<D::Elem>
    where
        D::Elem: Ord,
    {
        let name = single_name(name);
        let keys: Vec<D::Elem> = self.0.elems().collect();
        let hits = keys
            .iter()
            .map(|k| Term::<bool>::unbounded(&format!("{name}[{k:?}]")))
            .collect();
        Set::from_parts(keys, hits)
    }

    pub fn fresh_map<V: Domain>(&self, name: &str, values: &Dom<V>) -> Map<D::Elem, Sym<V::Elem>>
    where
        D::Elem: Ord,
    {
        let name = single_name(name);
        let listing = values.0.listing();
        let keys: Vec<D::Elem> = self.0.elems().collect();
        let vals = keys
            .iter()
            .map(|k| {
                let names = auto_names(&format!("{name}[{k:?}]"), V::Elem::arity());
                values.fresh_with(
                    &names.iter().map(String::as_str).collect::<Vec<_>>(),
                    listing.as_ref(),
                )
            })
            .collect();
        Map::from_parts(keys, vals)
    }
}

impl<D: Domain + Clone> Dom<D> {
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
    /// f\[D\] = {f(x) | x ∈ D}
    pub fn map<U: Shape>(&self, f: impl Fn(D::Elem) -> U) -> Dom<Elems<U>> {
        Dom(Elems::new(self.iter().map(f)))
    }

    pub fn step_by(&self, step: usize) -> Dom<Elems<D::Elem>> {
        Dom(Elems::from_vec(self.iter().step_by(step).collect()))
    }

    /// Dependent product:
    /// Σ_{i ∈ D} E(i) = {(i, j) | i ∈ D, j ∈ E(i)}
    #[allow(clippy::type_complexity)]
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
}

impl<A: Sort + Ord, D: Finite<Elem = A>> Dom<D> {
    /// A bijection D ≃ E, linked by channeling: to(k) = u ⇔ inv(u) = k.
    /// With to : D → E and inv: E → D both total, this makes them mutually inverse.
    pub fn equiv<B: Sort + Ord, E: Finite<Elem = B>>(
        &self,
        name: &str,
        other: &Dom<E>,
    ) -> Equiv<A, B> {
        let name = single_name(name);
        let keys: Vec<A> = self.0.elems().collect();
        let others: Vec<B> = other.0.elems().collect();
        assert_eq!(
            keys.len(),
            others.len(),
            "The number of elements on either side of the bijection `{name}` is different"
        );
        let to: Vec<Term<B>> = keys
            .iter()
            .map(|k| Term::from_ast(B::new_const(&format!("{name}[{k:?}]"))))
            .collect();
        let inv: Vec<Term<A>> = others
            .iter()
            .map(|u| Term::from_ast(A::new_const(&format!("{name}.inv[{u:?}]"))))
            .collect();
        // channeling: to[k] == u ⇔ inv[u] == k
        let mut channel = Vec::new();
        for (k, to_k) in keys.iter().zip(&to) {
            for (u, inv_u) in others.iter().zip(&inv) {
                channel.push(
                    to_k.eq(Term::lit(u.clone()))
                        .iff(inv_u.eq(Term::lit(k.clone()))),
                );
            }
        }
        let channel = Prop::all(channel);
        let (to_columns, inv_columns) = (other.0.columns(), self.0.columns());
        for x in &to {
            let range = other.0.contains(x) & channel.clone();
            B::declare(x, range.ast(), Some(&to_columns));
        }
        for x in &inv {
            let range = self.0.contains(x) & channel.clone();
            A::declare(x, range.ast(), Some(&inv_columns));
        }
        Equiv {
            to: Map::from_parts(keys, to),
            inv: Map::from_parts(others, inv),
        }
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
