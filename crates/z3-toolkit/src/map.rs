use std::{
    collections::BTreeMap,
    fmt::Debug,
    ops::{Index, Shl, Shr},
    rc::Rc,
};

use z3::ast::Dynamic;

use crate::{Finite, IntoDomain, IntoSym, Prop, Shape, Sort, Symbolic, Term, TermError};

/// f: K → V, a finite table
///
/// A table from host keys to symbolic values.
///
/// ホスト側のキーから記号の値への表。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let f = Map::from_fn(1..=3, |&k| Term::lit(k * k));
/// assert!(equiv(&f[2], &Term::lit(4)).holds());
/// ```
pub struct Map<K, V> {
    inner: Rc<BTreeMap<K, V>>,
}

impl<K, V> Clone for Map<K, V> {
    fn clone(&self) -> Self {
        Self {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl<K: Debug, V: Debug> Debug for Map<K, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.inner.iter()).finish()
    }
}

impl<K: Shape, V> Map<K, V> {
    /// dom(f), in key orde
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> + ExactSizeIterator {
        self.inner.keys()
    }

    /// f(k₁), ..., f(kₙ)
    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> + ExactSizeIterator {
        self.inner.values()
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> + ExactSizeIterator {
        self.inner.iter()
    }

    /// ∣dom(f)∣
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}

impl<K: Shape + Ord, V: Symbolic> Map<K, V> {
    pub(crate) fn from_pairs(pairs: impl IntoIterator<Item = (K, V)>) -> Self {
        Self {
            inner: Rc::new(pairs.into_iter().collect()),
        }
    }

    pub(crate) fn from_parts(keys: Vec<K>, vals: Vec<V>) -> Self {
        assert_eq!(keys.len(), vals.len());
        let n = keys.len();
        let map = Self::from_pairs(keys.into_iter().zip(vals));
        debug_assert_eq!(map.len(), n, "Duplicate keys");
        map
    }

    /// {k ↦ f(k) | k ∈ D}
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let f = Map::from_fn(1..=3, |&k| Prop::from(k % 2 == 0));
    /// assert!(equiv(&f[2], &Prop::from(true)).holds());
    /// ```
    pub fn from_fn<R: IntoDomain>(keys: R, f: impl Fn(&K) -> V) -> Self
    where
        R::Domain: Finite<Elem = K>,
    {
        Self::from_pairs(keys.domain().elems().map(|k| {
            let v = f(&k);
            (k, v)
        }))
    }

    /// f(k) if k ∈ dom(f)
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let f = Map::from_fn(1..=3, |&k| Term::lit(k));
    /// assert!(f.get(&4).is_none());
    /// ```
    pub fn get(&self, key: &K) -> Option<&V> {
        self.inner.get(key)
    }

    pub(crate) fn same_keys<W>(&self, other: &Map<K, W>) {
        assert!(
            self.keys().eq(other.keys()),
            "Tables with different keys can't be compared."
        );
    }

    pub(crate) fn map_vals<U: Symbolic>(&self, f: impl Fn(&K, &V) -> U) -> Map<K, U> {
        Map::from_pairs(self.iter().map(|(k, v)| (k.clone(), f(k, v))))
    }

    pub(crate) fn zip_with<W, U: Symbolic>(
        &self,
        other: &Map<K, W>,
        f: impl Fn(&V, &W) -> U,
    ) -> Map<K, U> {
        self.same_keys(other);
        Map::from_pairs(
            self.iter()
                .zip(other.values())
                .map(|((k, v), w)| (k.clone(), f(v, w))),
        )
    }
}

impl<K: Shape + Ord, V: Symbolic> Index<K> for Map<K, V> {
    type Output = V;
    fn index(&self, key: K) -> &Self::Output {
        self.get(&key)
            .unwrap_or_else(|| panic!("The key {key:?} is not in the table"))
    }
}

impl<K: Sort + Ord, V: Symbolic> Map<K, V> {
    /// f(t) = ite(t = ↑k₁, v₁, ite(t = ↑k₂, v₂, ... vₙ))
    ///
    /// Lookup by a symbolic key, assuming t ∈ dom(f); otherwise the result is vₙ.
    ///
    /// 記号のキーで引く。t ∈ dom(f) を前提とし、外れると vₙ になる。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let f = Map::from_fn(1..=3, |&k| Term::lit(k * 10));
    /// let t = (1..=3).domain().fresh("t");
    /// assert!(valid(&t.eq(2), &f.at(&t).eq(20)).holds());
    /// ```
    ///
    /// ## Panics
    /// If dom(f) = ∅.
    pub fn at(&self, key: &Term<K>) -> V {
        let mut entries = self.iter().rev();
        let (_, last) = entries.next().expect("Can't draw a blank table");
        entries.fold(last.clone(), |acc, (k, v)| {
            let cond = key.eq(Term::lit(k.clone()));
            V::ite(cond.ast(), v, &acc)
        })
    }
}

impl<K: Shape + Ord, V: Symbolic> IntoSym for Map<K, V> {
    type Out = Map<K, V>;
    fn into_sym(self) -> Self::Out {
        self
    }
}

impl<K: Shape + Ord, V: Symbolic> Symbolic for Map<K, V> {
    type Value = BTreeMap<K, V::Value>;

    fn ite(cond: &z3::ast::Bool, on_true: &Self, on_false: &Self) -> Self {
        on_true.zip_with(on_false, |t, f| V::ite(cond, t, f))
    }
    /// f = g ⇔ ⋀_{k ∈ D} f(k) = g(k)
    ///
    /// ## Panics
    /// If the keys differ. / キーが違うとき
    fn sym_eq(&self, rhs: &Self) -> Prop {
        self.same_keys(rhs);
        Prop::all(
            self.values()
                .zip(rhs.values())
                .map(|(lhs, rhs)| lhs.sym_eq(rhs)),
        )
    }
    fn read(&self, model: &z3::Model) -> Result<Self::Value, TermError> {
        self.iter()
            .map(|(k, v)| Ok((k.clone(), v.read(model)?)))
            .collect()
    }
    fn atoms(&self, out: &mut Vec<Dynamic>) {
        self.values().for_each(|v| v.atoms(out));
    }
}

/// f >> g = g ∘ f
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let f = Map::from_fn(1..=2, |&k| Term::lit(k + 1));
/// let g = Map::from_fn(2..=3, |&k| Term::lit(k * 10));
/// assert!(equiv(&(f >> g)[1], &Term::lit(20)).holds());
/// ```
impl<A: Sort + Ord, B: Sort + Ord, C: Symbolic> Shr<Map<B, C>> for Map<A, Term<B>> {
    type Output = Map<A, C>;
    fn shr(self, g: Map<B, C>) -> Self::Output {
        self.map_vals(|_, b| g.at(b))
    }
}

/// `g << f` = g ∘ f
impl<A: Sort + Ord, B: Sort + Ord, C: Symbolic> Shl<Map<A, Term<B>>> for Map<B, C> {
    type Output = Map<A, C>;
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn shl(self, f: Map<A, Term<B>>) -> Self::Output {
        f >> self
    }
}

/// to: A ≃ B, inv ∘ to = id_A, to ∘ inv = id_B
///
/// A bijection; made by [`Dom::equiv`](crate::Dom::equiv).
///
/// 全単射。[`Dom::equiv`](crate::Dom::equiv) から作る。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let e = [1, 2].domain().equiv("e", &[10, 20].domain());
/// assert!(valid(&e.to[1].eq(20), &e.inv[20].eq(1)).holds());
/// ```
pub struct Equiv<A: Sort, B: Sort> {
    pub to: Map<A, Term<B>>,
    pub inv: Map<B, Term<A>>,
}

impl<A: Sort, B: Sort> Clone for Equiv<A, B> {
    fn clone(&self) -> Self {
        Self {
            to: self.to.clone(),
            inv: self.inv.clone(),
        }
    }
}
impl<A: Sort, B: Sort> Equiv<A, B> {
    /// symm(e) = e⁻¹
    pub fn symm(&self) -> Equiv<B, A> {
        Equiv {
            to: self.inv.clone(),
            inv: self.to.clone(),
        }
    }
}
