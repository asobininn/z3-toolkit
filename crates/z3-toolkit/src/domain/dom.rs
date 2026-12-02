use std::fmt::Debug;

use crate::{
    Prop, Shape, Sym,
    domain::{Domain, Elems, Finite, IntoDomain, auto_names, single_name, split_names},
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

    pub fn map<U: Shape>(&self, f: impl Fn(D::Elem) -> U) -> Dom<Elems<U>> {
        Dom(Elems::new(self.iter().map(f)))
    }
}
