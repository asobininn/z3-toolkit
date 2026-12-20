use std::ops::Index;

#[doc(hidden)]
pub use crate::term::{pair, unpair};
use crate::{
    Dom, Domain, Elems, Encodable, IntoDomain, IntoSym, Join, Map, Optimizer, Ordered, Prop, Q,
    Quantify, Set, Shape, Solver, Sort, Symbolic, Term,
    domain::{Candidates, Interval},
};
use z3::ast::Ast;
#[doc(hidden)]
pub use z3_toolkit_derive::{__constraints, __prop};

/// Emits already-expanded tokens untouched by the outer rewrite.
#[doc(hidden)]
#[macro_export]
macro_rules! __done {
    ($($t:tt)*) => {
        $($t)*
    };
}

// ========================================

pub trait ToSym {
    fn __sym(&self) -> Self;
}

impl<T: Clone> ToSym for T {
    fn __sym(&self) -> Self {
        self.clone()
    }
}

// ========================================

/// Clones a leaf;
pub trait Common<R: Sort>: Sort {
    type Out: Sort;
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out>;
    fn lift_rhs(rhs: Term<R>) -> Term<Self::Out>;
}

macro_rules! common_join {
    ($($lhs:ty, $rhs:ty);*) => {
        $(impl Common<$rhs> for $lhs {
            type Out = <$lhs as Join<$rhs>>::Out;
            fn lift_lhs(lhs: Term<$lhs>) -> Term<Self::Out> {
                <$lhs as Join<$rhs>>::lift_lhs(lhs)
            }
            fn lift_rhs(rhs: Term<$rhs>) -> Term<Self::Out> {
                <$lhs as Join<$rhs>>::lift_rhs(rhs)
            }
        })*
    };
}
common_join!(i64, i64; i64, Q; Q, i64; Q, Q);

impl Common<bool> for bool {
    type Out = bool;
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out> {
        lhs
    }
    fn lift_rhs(rhs: Term<bool>) -> Term<Self::Out> {
        rhs
    }
}
impl<E: Encodable> Common<E> for E {
    type Out = E;
    fn lift_lhs(lhs: Term<Self>) -> Term<Self::Out> {
        lhs
    }
    fn lift_rhs(rhs: Term<E>) -> Term<Self::Out> {
        rhs
    }
}

pub trait __Eq<R> {
    type Output;
    fn __eq(&self, rhs: &R) -> Self::Output;
}
pub trait __Ord<R> {
    type Output;
    fn __lt(&self, rhs: &R) -> Self::Output;
    fn __le(&self, rhs: &R) -> Self::Output;
}

impl<T: PartialEq> __Eq<T> for T {
    type Output = bool;
    fn __eq(&self, rhs: &T) -> Self::Output {
        self == rhs
    }
}
impl<T: PartialOrd> __Ord<T> for T {
    type Output = bool;
    fn __lt(&self, rhs: &T) -> Self::Output {
        self < rhs
    }
    fn __le(&self, rhs: &T) -> Self::Output {
        self <= rhs
    }
}

impl<L: Common<R>, R: Sort> __Eq<Term<R>> for Term<L> {
    type Output = Prop;
    fn __eq(&self, rhs: &Term<R>) -> Self::Output {
        L::lift_lhs(self.clone()).eq(L::lift_rhs(rhs.clone()))
    }
}
impl<L: Common<R>, R: Sort> __Ord<Term<R>> for Term<L>
where
    L::Out: Ordered,
{
    type Output = Prop;
    fn __lt(&self, rhs: &Term<R>) -> Self::Output {
        L::lift_lhs(self.clone()).lt(L::lift_rhs(rhs.clone()))
    }
    fn __le(&self, rhs: &Term<R>) -> Self::Output {
        L::lift_lhs(self.clone()).le(L::lift_rhs(rhs.clone()))
    }
}

macro_rules! with_literal {
    ($($host:ty),*) => {
        $(
            impl<L: Common<$host>> __Eq<$host> for Term<L> {
                type Output = Prop;
                fn __eq(&self, rhs: &$host) -> Prop {
                    self.__eq(&Term::lit(*rhs))
                }
            }
            impl<R: Sort> __Eq<Term<R>> for $host
            where
                $host: Common<R>,
            {
                type Output = Prop;
                fn __eq(&self, rhs: &Term<R>) -> Prop {
                    Term::lit(*self).__eq(rhs)
                }
            }
        )*
    };
}
with_literal!(i64, Q, bool);

macro_rules! with_literal_ord {
    ($($host:ty),*) => {
        $(
            impl<L: Common<$host>> __Ord<$host> for Term<L>
            where
                L::Out: Ordered,
            {
                type Output = Prop;
                fn __lt(&self, rhs: &$host) -> Prop {
                    self.__lt(&Term::lit(*rhs))
                }
                fn __le(&self, rhs: &$host) -> Prop {
                    self.__le(&Term::lit(*rhs))
                }
            }
            impl<R: Sort> __Ord<Term<R>> for $host
            where
                $host: Common<R>,
                <$host as Common<R>>::Out: Ordered,
            {
                type Output = Prop;
                fn __lt(&self, rhs: &Term<R>) -> Prop {
                    Term::lit(*self).__lt(rhs)
                }
                fn __le(&self, rhs: &Term<R>) -> Prop {
                    Term::lit(*self).__le(rhs)
                }
            }
        )*
    };
}
with_literal_ord!(i64, Q);

impl<E: Encodable> __Eq<E> for Term<E> {
    type Output = Prop;
    fn __eq(&self, rhs: &E) -> Self::Output {
        self.eq(*rhs)
    }
}
impl<E: Encodable> __Eq<Term<E>> for E {
    type Output = Prop;
    fn __eq(&self, rhs: &Term<E>) -> Self::Output {
        rhs.eq(*self)
    }
}
impl<E: Encodable> __Ord<E> for Term<E> {
    type Output = Prop;
    fn __lt(&self, rhs: &E) -> Self::Output {
        self.lt(*rhs)
    }
    fn __le(&self, rhs: &E) -> Self::Output {
        self.le(*rhs)
    }
}
impl<E: Encodable> __Ord<Term<E>> for E {
    type Output = Prop;
    fn __lt(&self, rhs: &Term<E>) -> Self::Output {
        rhs.gt(*self)
    }
    fn __le(&self, rhs: &Term<E>) -> Self::Output {
        rhs.ge(*self)
    }
}

impl __Eq<Prop> for Prop {
    type Output = Prop;
    fn __eq(&self, rhs: &Prop) -> Self::Output {
        self.iff(rhs)
    }
}
impl __Eq<bool> for Prop {
    type Output = Prop;
    fn __eq(&self, rhs: &bool) -> Self::Output {
        self.iff(*rhs)
    }
}

impl<K: Shape + Ord, V: Symbolic> __Eq<Map<K, V>> for Map<K, V> {
    type Output = Prop;
    fn __eq(&self, rhs: &Map<K, V>) -> Self::Output {
        self.sym_eq(rhs)
    }
}
impl<T: Shape + Ord> __Eq<Set<T>> for Set<T> {
    type Output = Prop;
    fn __eq(&self, rhs: &Set<T>) -> Self::Output {
        self.sym_eq(rhs)
    }
}

// Symbolic × Symbolic is not here:
// the `PartialEq` blanket impl may overlap it (std may add `PartialEq`
// for arrays and tuples)
impl<T: Sort + PartialEq, const N: usize> __Eq<[T; N]> for [Term<T>; N] {
    type Output = Prop;
    fn __eq(&self, rhs: &[T; N]) -> Prop {
        self.sym_eq(&rhs.lit())
    }
}
impl<T: Sort + PartialEq, const N: usize> __Eq<[Term<T>; N]> for [T; N] {
    type Output = Prop;
    fn __eq(&self, rhs: &[Term<T>; N]) -> Prop {
        self.lit().sym_eq(rhs)
    }
}
macro_rules! shape_eq {
    ([$($T:ident),+], $sym:ty, $host:ty) => {
        impl<$($T: Sort + PartialEq),+> __Eq<$host> for $sym {
            type Output = Prop;
            fn __eq(&self, rhs: &$host) -> Prop {
                self.sym_eq(&rhs.lit())
            }
        }
        impl<$($T: Sort + PartialEq),+> __Eq<$sym> for $host {
            type Output = Prop;
            fn __eq(&self, rhs: &$sym) -> Prop {
                self.lit().sym_eq(rhs)
            }
        }
    };
}
shape_eq!([A, B], (Term<A>, Term<B>), (A, B));
shape_eq!([A, B, C], (Term<A>, Term<B>, Term<C>), (A, B, C));
shape_eq!(
    [A, B, C, D],
    (Term<A>, Term<B>, Term<C>, Term<D>),
    (A, B, C, D)
);

// ========================================

// short-circuits on host `bool`s (the right side is a closure).

pub trait __And<R> {
    type Output;
    fn __and(self, rhs: impl FnOnce() -> R) -> Self::Output;
}
pub trait __Or<R> {
    type Output;
    fn __or(self, rhs: impl FnOnce() -> R) -> Self::Output;
}

impl __And<bool> for bool {
    type Output = bool;
    fn __and(self, rhs: impl FnOnce() -> bool) -> Self::Output {
        self && rhs()
    }
}
impl __Or<bool> for bool {
    type Output = bool;
    fn __or(self, rhs: impl FnOnce() -> bool) -> Self::Output {
        self || rhs()
    }
}

macro_rules! bool_with_sym {
    ($($rhs:ty),*) => {
        $(
            impl __And<$rhs> for bool {
                type Output = Prop;
                fn __and(self, rhs: impl FnOnce() -> $rhs) -> Prop {
                    if self { rhs().into() } else { Prop::from(false) }
                }
            }
            impl __Or<$rhs> for bool {
                type Output = Prop;
                fn __or(self, rhs: impl FnOnce() -> $rhs) -> Prop {
                    if self { Prop::from(true) } else { rhs().into() }
                }
            }
        )*
    };
}
bool_with_sym!(Prop, Term<bool>);

macro_rules! sym_with_any {
    ($($lhs:ty),*) => {
        $(
            impl<R: Into<Prop>> __And<R> for $lhs {
                type Output = Prop;
                fn __and(self, rhs: impl FnOnce() -> R) -> Prop {
                    Prop::from(self).and(rhs())
                }
            }
            impl<R: Into<Prop>> __Or<R> for $lhs {
                type Output = Prop;
                fn __or(self, rhs: impl FnOnce() -> R) -> Prop {
                    Prop::from(self).or(rhs())
                }
            }
        )*
    };
}
sym_with_any!(Prop, Term<bool>);

// ========================================
pub trait __If {
    fn __if<T: IntoSym, E: IntoSym<Out = T::Out>>(
        self,
        on_true: impl FnOnce() -> T,
        on_false: impl FnOnce() -> E,
    ) -> T::Out;
}

impl __If for bool {
    fn __if<T: IntoSym, E: IntoSym<Out = T::Out>>(
        self,
        on_true: impl FnOnce() -> T,
        on_false: impl FnOnce() -> E,
    ) -> T::Out {
        if self {
            on_true().into_sym()
        } else {
            on_false().into_sym()
        }
    }
}
impl __If for Prop {
    fn __if<T: IntoSym, E: IntoSym<Out = T::Out>>(
        self,
        on_true: impl FnOnce() -> T,
        on_false: impl FnOnce() -> E,
    ) -> T::Out {
        T::Out::ite(self.ast(), &on_true().into_sym(), &on_false().into_sym())
    }
}
impl __If for Term<bool> {
    fn __if<T: IntoSym, E: IntoSym<Out = T::Out>>(
        self,
        on_true: impl FnOnce() -> T,
        on_false: impl FnOnce() -> E,
    ) -> T::Out {
        Prop::from(self).__if(on_true, on_false)
    }
}

// ========================================

/// A `match` scrutinee: candidates with their conditions
pub trait Scrut {
    type Host;
    fn __cands(&self) -> Vec<(Self::Host, Option<Prop>)>;
}

pub fn __match<S: Scrut, R: IntoSym>(scrut: S, arms: impl Fn(S::Host) -> R) -> R::Out {
    let mut cands = scrut.__cands();
    let (last, _) = cands.pop().expect("The match scrutinee has no candidates");
    cands
        .into_iter()
        .rev()
        .fold(arms(last).into_sym(), |acc, (val, cond)| {
            let cond = cond.expect("A host scrutinee has exactly one candidate");
            R::Out::ite(cond.ast(), &arms(val).into_sym(), &acc)
        })
}

macro_rules! host_scrut {
    ($($t:ty),*) => {
        $(impl Scrut for $t {
            type Host = $t;
            fn __cands(&self) -> Vec<($t, Option<Prop>)> {
                vec![(self.clone(), None)]
            }
        })*
    };
}
host_scrut!(
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    bool,
    char,
    Q,
    &'static str,
    String
);

impl<E: Encodable> Scrut for E {
    type Host = E;
    fn __cands(&self) -> Vec<(Self::Host, Option<Prop>)> {
        vec![(*self, None)]
    }
}
impl<T: Clone> Scrut for Option<T> {
    type Host = Option<T>;
    fn __cands(&self) -> Vec<(Self::Host, Option<Prop>)> {
        vec![(self.clone(), None)]
    }
}
impl<T: Sort> Scrut for Term<T> {
    type Host = T;
    fn __cands(&self) -> Vec<(Self::Host, Option<Prop>)> {
        T::cases(self)
            .into_iter()
            .map(|v| (v.clone(), Some(self.eq(Term::lit(v)))))
            .collect()
    }
}
impl Scrut for Prop {
    type Host = bool;
    fn __cands(&self) -> Vec<(bool, Option<Prop>)> {
        vec![(false, Some(!self.clone())), (true, Some(self.clone()))]
    }
}

impl<A: Scrut, B: Scrut> Scrut for (A, B)
where
    A::Host: Clone,
    B::Host: Clone,
{
    type Host = (A::Host, B::Host);
    fn __cands(&self) -> Vec<(Self::Host, Option<Prop>)> {
        let rhs = self.1.__cands();
        let mut out = Vec::new();
        for (a, ca) in self.0.__cands() {
            for (b, cb) in &rhs {
                out.push(((a.clone(), b.clone()), and_cond(&ca, cb)));
            }
        }
        out
    }
}
impl<A: Scrut, B: Scrut, C: Scrut> Scrut for (A, B, C)
where
    A::Host: Clone,
    B::Host: Clone,
    C::Host: Clone,
{
    type Host = (A::Host, B::Host, C::Host);
    fn __cands(&self) -> Vec<(Self::Host, Option<Prop>)> {
        let pairs = (Pair(&self.0), Pair(&self.1)).__cands();
        let rhs = self.2.__cands();
        let mut out = Vec::new();
        for ((a, b), cab) in pairs {
            for (c, cc) in &rhs {
                out.push(((a.clone(), b.clone(), c.clone()), and_cond(&cab, cc)));
            }
        }
        out
    }
}

fn and_cond(lhs: &Option<Prop>, rhs: &Option<Prop>) -> Option<Prop> {
    match (lhs, rhs) {
        (None, None) => None,
        (Some(c), None) | (None, Some(c)) => Some(c.clone()),
        (Some(l), Some(r)) => Some(l.and(r)),
    }
}

/// A container for grouping by reference
struct Pair<'a, S>(&'a S);

impl<S: Scrut> Scrut for Pair<'_, S> {
    type Host = S::Host;
    fn __cands(&self) -> Vec<(S::Host, Option<Prop>)> {
        self.0.__cands()
    }
}

// ========================================

pub trait __Idx<I> {
    type Output;
    fn __idx(&self, i: &I) -> Self::Output;
}

impl<T: ?Sized + Index<I>, I: Clone> __Idx<I> for T
where
    T::Output: Clone + Sized,
{
    type Output = T::Output;
    fn __idx(&self, i: &I) -> Self::Output {
        self[i.clone()].clone()
    }
}
// Per shape: `__Idx<Sym<K>>` overlaps the `Index` blanket impl (E0119).
// 形ごとに書く：`__Idx<Sym<K>>` は `Index` のブランケット実装と重なる（E0119）。
impl<K: Sort + Ord, V: Symbolic> __Idx<Term<K>> for Map<K, V> {
    type Output = V;
    fn __idx(&self, i: &Term<K>) -> Self::Output {
        self.at(i)
    }
}
impl<K: Sort + Ord, V: Symbolic, const N: usize> __Idx<[Term<K>; N]> for Map<[K; N], V> {
    type Output = V;
    fn __idx(&self, i: &[Term<K>; N]) -> Self::Output {
        self.at(i)
    }
}
macro_rules! tuple_idx {
    ($($K:ident),+) => {
        impl<$($K: Sort + Ord,)+ V: Symbolic> __Idx<($(Term<$K>,)+)> for Map<($($K,)+), V> {
            type Output = V;
            fn __idx(&self, i: &($(Term<$K>,)+)) -> Self::Output {
                self.at(i)
            }
        }
    };
}
tuple_idx!(A, B);
tuple_idx!(A, B, C);
tuple_idx!(A, B, C, D);

impl<S: IntoSym + Clone> __Idx<Term<i64>> for [S] {
    type Output = S::Out;
    fn __idx(&self, i: &Term<i64>) -> S::Out {
        at_position(self, i)
    }
}
impl<S: IntoSym + Clone> __Idx<Term<i64>> for Vec<S> {
    type Output = S::Out;
    fn __idx(&self, i: &Term<i64>) -> S::Out {
        at_position(self, i)
    }
}
impl<S: IntoSym + Clone, const N: usize> __Idx<Term<i64>> for [S; N] {
    type Output = S::Out;
    fn __idx(&self, i: &Term<i64>) -> S::Out {
        at_position(self, i)
    }
}

/// xs[i] = ite(i=0, x₀, ..., xₙ₋₁))
fn at_position<S: IntoSym + Clone>(items: &[S], i: &Term<i64>) -> S::Out {
    let (last, rest) = items.split_last().expect("Can't index an empty sequence");
    rest.iter()
        .enumerate()
        .rev()
        .fold(last.clone().into_sym(), |acc, (k, item)| {
            S::Out::ite(i.eq(k as i64).ast(), &item.clone().into_sym(), &acc)
        })
}

// ========================================

/// A generator, called as a method so autoderef reads it through any number of references
pub trait __Source {
    type Src;
    fn __source(&self) -> Self::Src;
}

impl<D: Domain + Clone> __Source for D {
    type Src = Dom<D>;
    fn __source(&self) -> Self::Src {
        self.domain()
    }
}
impl<T: Shape + Ord> __Source for Set<T> {
    type Src = Set<T>;
    fn __source(&self) -> Self::Src {
        self.clone()
    }
}

macro_rules! source_by_ref {
    ($([$($g:tt)*] $ty:ty => $out:ty;)*) => {$(
        impl<$($g)*> __Source for $ty {
            type Src = $out;
            fn __source(&self) -> $out {
                self.domain()
            }
        }
    )*};
}
source_by_ref! {
    [] std::ops::Range<i64> => Dom<Interval>;
    [] std::ops::RangeInclusive<i64> => Dom<Interval>;
    [T: Shape, const N: usize] [T; N] => Dom<Elems<T>>;
    [T: Shape] [T] => Dom<Elems<T>>;
    [T: Shape] Vec<T> => Dom<Elems<T>>;
}

pub fn __prop(value: impl Into<Prop>) -> Prop {
    value.into()
}

/// A binder guard: a `bool` filters host-side, a `Prop` is conjoined to the candidate condition
pub trait Guard {
    fn __guard(self) -> Option<Option<Prop>>;
}

impl Guard for bool {
    fn __guard(self) -> Option<Option<Prop>> {
        self.then_some(None)
    }
}
impl Guard for Prop {
    fn __guard(self) -> Option<Option<Prop>> {
        Some(Some(self))
    }
}
impl Guard for Term<bool> {
    fn __guard(self) -> Option<Option<Prop>> {
        Some(Some(self.into()))
    }
}

/// Guarded candidate
pub struct Guarded<T> {
    cands: Vec<(T, Option<Prop>)>,
}

impl<T: Clone> Candidates for Guarded<T> {
    type Elem = T;
    fn candidates(&self) -> Vec<(Self::Elem, Option<Prop>)> {
        self.cands.clone()
    }
}

/// c'(x) = c(x) ∧ g(x)
pub fn __guard<C: Quantify, G: Guard>(
    source: &C,
    guard: impl Fn(C::Elem) -> G,
) -> Guarded<C::Elem> {
    let cands = source
        .candidates()
        .into_iter()
        .filter_map(|(e, cond)| {
            let extra = guard(e.clone()).__guard()?;
            Some((e, and_cond(&cond, &extra)))
        })
        .collect();
    Guarded { cands }
}

/// Membership `x in D`
pub trait __Member<R> {
    fn __member(&self, rhs: &R) -> Prop;
}

impl<T: Sort + PartialEq, D: Domain<Elem = T>> __Member<Dom<D>> for Term<T> {
    fn __member(&self, rhs: &Dom<D>) -> Prop {
        rhs.contains(self)
    }
}
impl<T: Sort + PartialEq, D: Domain<Elem = T>, const N: usize> __Member<Dom<D>> for [Term<T>; N] {
    fn __member(&self, rhs: &Dom<D>) -> Prop {
        Prop::all(self.iter().map(|x| rhs.contains(x)))
    }
}
impl<T: Sort + PartialEq, D: Domain<Elem = T>> __Member<Dom<D>> for Vec<Term<T>> {
    fn __member(&self, rhs: &Dom<D>) -> Prop {
        Prop::all(self.iter().map(|x| rhs.contains(x)))
    }
}
impl<T: Sort + Ord> __Member<Set<T>> for Term<T> {
    fn __member(&self, rhs: &Set<T>) -> Prop {
        rhs.contains_term(self)
    }
}
impl<T: Shape + Ord> __Member<Set<T>> for T {
    fn __member(&self, rhs: &Set<T>) -> Prop {
        rhs.contains(self)
    }
}
impl<T: Shape, D: Domain<Elem = T>> __Member<Dom<D>> for T {
    fn __member(&self, rhs: &Dom<D>) -> Prop {
        Prop::from_ast(rhs.contains(&Shape::lit(self)).ast().simplify())
    }
}

pub fn __in<L: __Member<R>, R>(lhs: &L, rhs: R) -> Prop {
    lhs.__member(&rhs)
}

// ========================================

pub trait Sink {
    fn __add(&mut self, prop: Prop);
    fn __as_sink(&mut self) -> &mut dyn Sink
    where
        Self: Sized,
    {
        self
    }
}

impl Sink for Solver {
    fn __add(&mut self, prop: Prop) {
        self.add(prop);
    }
}

impl Sink for Optimizer {
    fn __add(&mut self, prop: Prop) {
        self.add(prop);
    }
}

/// Collects the body of a symbolic `if` to assert as implications afterwards.
#[derive(Default)]
pub struct Collector(pub Vec<Prop>);
impl Sink for Collector {
    fn __add(&mut self, prop: Prop) {
        assert!(
            prop.label_tag().is_none(),
            "Labels can't be used under an `if` on a symbolic condition"
        );
        self.0.push(prop);
    }
}

/// A top-level `if`: an ordinary `if` on a host condition; on a symbolic one each item becomes
/// c → p (¬c → p for `else`), losing its label
pub trait AddIf {
    fn __add_if(
        self,
        sink: &mut dyn Sink,
        on_true: impl FnOnce(&mut dyn Sink),
        on_false: impl FnOnce(&mut dyn Sink),
    );
}

impl AddIf for bool {
    fn __add_if(
        self,
        sink: &mut dyn Sink,
        on_true: impl FnOnce(&mut dyn Sink),
        on_false: impl FnOnce(&mut dyn Sink),
    ) {
        if self { on_true(sink) } else { on_false(sink) }
    }
}
impl AddIf for Prop {
    fn __add_if(
        self,
        sink: &mut dyn Sink,
        on_true: impl FnOnce(&mut dyn Sink),
        on_false: impl FnOnce(&mut dyn Sink),
    ) {
        let (mut then, mut other) = (Collector::default(), Collector::default());
        on_true(&mut then);
        on_false(&mut other);
        for p in then.0 {
            sink.__add(self.implies(p));
        }
        for p in other.0 {
            sink.__add((!self.clone()).implies(p));
        }
    }
}
impl AddIf for Term<bool> {
    fn __add_if(
        self,
        sink: &mut dyn Sink,
        on_true: impl FnOnce(&mut dyn Sink),
        on_false: impl FnOnce(&mut dyn Sink),
    ) {
        Prop::from(self).__add_if(sink, on_true, on_false);
    }
}
