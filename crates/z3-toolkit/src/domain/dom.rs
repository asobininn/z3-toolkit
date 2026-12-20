use std::{
    fmt::Debug,
    ops::{BitAnd, BitOr, BitXor, Sub},
};

use crate::{
    Equiv, Map, Prop, Set, Shape, Sym, Symbolic, Term,
    domain::{
        Distinct, Domain, Elems, Finite, Increasing, IntoDomain, OffDiag, Power, Product,
        auto_names, single_name, split_names,
    },
};

/// A domain with the builder methods.
///
/// 組み立てのメソッドを持つドメイン。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let odd = (1..=5).domain().filter(|x| x % 2 == 1);
/// assert_eq!(odd.iter().collect::<Vec<_>>(), [1, 3, 5]);
/// ```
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
    /// x ∈ D
    ///
    /// A fresh variable in D; one space-separated name per atom.
    ///
    /// D の新しい変数。名前は原子ごとに1つ、空白区切り。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let [x, y] = (1..=3).domain().power::<2>().fresh("x y");
    /// assert!(valid(&x.eq(3), &(x + y).ge(4)).holds());
    /// ```
    ///
    /// ## Panics
    /// If the number of names differs from the arity.
    ///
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

    /// [x₀, ..., xₙ₋₁], xᵢ ∈ D
    ///
    /// n fresh variables named `name0`, `name1`, ... .
    ///
    /// `name0`, `name1`, ... という名前の新しい変数を n 個。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let xs = (1..=3).domain().fresh_n("x", 2);
    /// assert_eq!(xs[1].to_string(), "x1");
    /// ```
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
    /// S ⊆ D
    ///
    /// A fresh subset of D.
    ///
    /// D の新しい部分集合。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let s = (1..=3).domain().fresh_set("s");
    /// assert!(valid(&s.contains(&2), &s.len().ge(1)).holds());
    /// ```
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

    /// f: D → V
    ///
    /// A fresh function from D to V, one variable per key.
    ///
    /// D から V への新しい関数。キーごとに変数を1つ作る。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let f = (1..=3).domain().fresh_map("f", &(0..=9).domain());
    /// // f(1) = 9 ⊨ f(1) + f(2) ≥ 9, since f(2) ∈ [0, 9]
    /// assert!(valid(&f[1].eq(9), &(f[1].clone() + f[2].clone()).ge(9)).holds());
    /// ```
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
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert_eq!((1..=2).domain().product([true, false]).len(), 4);
    /// ```
    pub fn product<R: IntoDomain>(&self, other: R) -> Dom<Product<D, R::Domain>>
    where
        R::Domain: Finite,
    {
        Dom(Product {
            lhs: self.0.clone(),
            rhs: other.domain(),
        })
    }

    /// Dᴺ
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert_eq!((1..=3).domain().power::<2>().len(), 9);
    /// ```
    pub fn power<const N: usize>(&self) -> Dom<Power<D, N>> {
        Dom(Power {
            base: self.0.clone(),
        })
    }

    /// {x ∈ Dᴺ | i ≠ j ⇒ xᵢ ≠ xⱼ}
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert_eq!((1..=3).domain().distinct::<2>().len(), 6);
    /// ```
    pub fn distinct<const N: usize>(&self) -> Dom<Distinct<D, N>> {
        Dom(Distinct {
            base: self.0.clone(),
        })
    }

    /// {x ∈ Dᴺ | x₁ < ... < xₙ}
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let [x, y] = (1..=3).domain().increasing::<2>().fresh("x y");
    /// // x = 2 ⊨ y = 3, since x < y ≤ 3
    /// assert!(valid(&x.eq(2), &y.eq(3)).holds());
    /// ```
    pub fn increasing<const N: usize>(&self) -> Dom<Increasing<D, N>> {
        Dom(Increasing {
            base: self.0.clone(),
        })
    }

    /// {(x, y) ∈ D² | x ≠ y}
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let (x, y) = (1..=2).domain().off_diag().fresh("x y");
    /// // x = 1 ⊨ y = 2, since x ≠ y
    /// assert!(valid(&x.eq(1), &y.eq(2)).holds());
    /// ```
    pub fn off_diag(&self) -> Dom<OffDiag<D>> {
        Dom(OffDiag {
            base: self.0.clone(),
        })
    }
}

impl<D: Finite + Clone> Dom<D> {
    /// ∣D∣
    pub fn len(&self) -> usize {
        self.0.elems().count()
    }

    pub fn is_empty(&self) -> bool {
        self.0.elems().next().is_none()
    }

    pub fn iter(&self) -> impl Iterator<Item = D::Elem> + '_ {
        self.0.elems()
    }

    /// {x ∈ D | p(x)}
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// assert_eq!((1..=5).domain().filter(|x| x % 2 == 0).len(), 2);
    /// ```
    pub fn filter(&self, pred: impl Fn(&D::Elem) -> bool) -> Dom<Elems<D::Elem>> {
        Dom(Elems::from_vec(self.iter().filter(|e| pred(e)).collect()))
    }

    /// f\[D\] = {f(x) | x ∈ D}
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let d = [-1, 1, 2].domain().map(|x: i64| x * x);
    /// assert_eq!(d.iter().collect::<Vec<_>>(), [1, 4]);
    /// ```
    pub fn map<U: Shape>(&self, f: impl Fn(D::Elem) -> U) -> Dom<Elems<U>> {
        Dom(Elems::new(self.iter().map(f)))
    }

    /// {e₀, eₖ, e₂ₖ, ...}
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let d = (1..=5).domain().step_by(2);
    /// assert_eq!(d.iter().collect::<Vec<_>>(), [1, 3, 5]);
    /// ```
    pub fn step_by(&self, step: usize) -> Dom<Elems<D::Elem>> {
        Dom(Elems::from_vec(self.iter().step_by(step).collect()))
    }

    /// Dependent product:
    /// Σ_{i ∈ D} E(i) = {(i, j) | i ∈ D, j ∈ E(i)}
    ///
    /// The dependent product.
    ///
    /// 依存する直積。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let d = (1..=3).domain().sigma(|&i| 1..i);
    /// assert_eq!(d.iter().collect::<Vec<_>>(), [(2, 1), (3, 1), (3, 2)]);
    /// ```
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

impl<A: Shape + Ord, D: Finite<Elem = A>> Dom<D> {
    /// to: D ≃ E, to(k) = u ⇔ inv(u) = k
    ///
    /// A fresh bijection; `to` and `inv` are total, so they are mutually inverse.
    ///
    /// 新しい全単射。`to` と `inv` はどちらも全域なので互いに逆。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let e = [1, 2].domain().equiv("e", &[10, 20].domain());
    /// assert!(valid(&e.to[1].eq(20), &e.inv[10].eq(2)).holds());
    /// ```
    ///
    /// ## Panics
    /// If ∣D∣ ≠ ∣E∣.
    pub fn equiv<B: Shape + Ord, E: Finite<Elem = B>>(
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
        let to: Vec<Sym<B>> = keys
            .iter()
            .map(|k| new_sym::<B>(&format!("{name}[{k:?}]")))
            .collect();
        let inv: Vec<Sym<A>> = others
            .iter()
            .map(|u| new_sym::<A>(&format!("{name}.inv[{u:?}]")))
            .collect();
        // channeling: to[k] == u ⇔ inv[u] == k
        let mut channel = Vec::new();
        for (k, to_k) in keys.iter().zip(&to) {
            for (u, inv_u) in others.iter().zip(&inv) {
                channel.push(to_k.sym_eq(&u.lit()).iff(inv_u.sym_eq(&k.lit())));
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

/// name(x) = base (arity = 1), name(xᵢ) = base.i (arity > 1)
///
/// Fresh constants, one name per atom.
fn new_sym<T: Shape>(base: &str) -> Sym<T> {
    if T::arity() == 1 {
        return T::new_sym(&[base]);
    }
    let names: Vec<String> = (0..T::arity()).map(|i| format!("{base}.{i}")).collect();
    T::new_sym(&names.iter().map(String::as_str).collect::<Vec<_>>())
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
