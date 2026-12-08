use z3::ast::{Ast, Bool};

use crate::{
    Arith, IntoSym, Operand, Prop, Set, Shape, Sort, Term,
    domain::{Finite, consume::sealed::Candidates},
};

pub(crate) mod sealed {
    use crate::Prop;
    /// [(e, c(e))], where `None` is ⊤ and emits no ite
    ///
    /// Candidates with their membership condition.
    ///
    /// 候補と、その所属の条件。
    pub trait Candidates {
        type Elem: Clone;
        fn candidates(&self) -> Vec<(Self::Elem, Option<Prop>)>;
    }
}

impl<D: Finite> Candidates for D {
    type Elem = D::Elem;
    fn candidates(&self) -> Vec<(Self::Elem, Option<Prop>)> {
        let elems: Vec<D::Elem> = self.elems().collect();
        // i ≠ j ⇒ eᵢ ≠ eⱼ elems must not repeat
        debug_assert!(
            elems
                .iter()
                .enumerate()
                .all(|(i, e)| !elems[..i].contains(e)),
            "`Finite::elems` returned a duplicate element"
        );
        elems.into_iter().map(|e| (e, None)).collect()
    }
}

/// [(e, c)] ↦ [guard(c, body(e))], or body(e) if c = ⊤
///
/// ```text
/// guarded([(1, None), (2, Some(c))], f, →) = [f(1), c → f(2)]
/// ```
fn guarded<T, R>(
    candidates: Vec<(T, Option<Prop>)>,
    body: impl Fn(T) -> R,
    guard: impl Fn(&Prop, R) -> R,
) -> Vec<R> {
    candidates
        .into_iter()
        .map(|(e, cond)| {
            let val = body(e);
            match cond {
                Some(cond) => guard(&cond, val),
                None => val,
            }
        })
        .collect()
}

/// ∀, ∃, ∃!, Σ over a finite domain
///
/// Quantifiers expanded over the elements.
///
/// 要素ごとに展開する量化子。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// let p = (1..=3).domain().forall(|i| x.gt(i));
/// assert!(valid(&x.eq(4), &p).holds());
/// ```
pub trait Quantify: Candidates {
    /// ∀x ∈ s. body(x) ≡ ⋀ₓ (c(x) → body(x))
    fn forall<R: Into<Prop>>(&self, body: impl Fn(Self::Elem) -> R) -> Prop {
        Prop::all(guarded(
            self.candidates(),
            |e| body(e).into(),
            |c, p| c.implies(p),
        ))
    }

    /// ∃x ∈ s. body(x) ≡ ⋁ₓ (c(x) ∧ body(x))
    fn exists<R: Into<Prop>>(&self, body: impl Fn(Self::Elem) -> R) -> Prop {
        Prop::any(guarded(
            self.candidates(),
            |e| body(e).into(),
            |c, p| c.and(p),
        ))
    }

    /// ∃!x ∈ s. body(x) ≡ Σₓ [c(x) ∧ body(x)] = 1
    fn exists_one<R: Into<Prop>>(&self, body: impl Fn(Self::Elem) -> R) -> Prop {
        self.exactly(1, body)
    }

    /// Σₓ [c(x) ∧ body(x)] = n
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let p = (1..=4).domain().exactly(2, |i| i % 2 == 0);
    /// assert!(valid(&Prop::from(true), &p).holds());
    /// ```
    ///
    /// ## Panics
    /// If `n > i32::MAX`.
    fn exactly<R: Into<Prop>>(&self, n: usize, body: impl Fn(Self::Elem) -> R) -> Prop {
        pb(self, body, Bool::pb_eq, n)
    }

    /// Σₓ [c(x) ∧ body(x)] ≥ n
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let p = (1..=4).domain().at_least(2, |i| i > 2);
    /// assert!(valid(&Prop::from(true), &p).holds());
    /// ```
    fn at_least<R: Into<Prop>>(&self, n: usize, body: impl Fn(Self::Elem) -> R) -> Prop {
        pb(self, body, Bool::pb_ge, n)
    }

    /// Σₓ [c(x) ∧ body(x)] ≤ n
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let p = (1..=4).domain().at_most(1, |i| i > 3);
    /// assert!(valid(&Prop::from(true), &p).holds());
    /// ```
    fn at_most<R: Into<Prop>>(&self, n: usize, body: impl Fn(Self::Elem) -> R) -> Prop {
        pb(self, body, Bool::pb_le, n)
    }

    /// Σₓ ite(c(x), body(x), 0), where Σ ∅ = 0
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let s = (1..=3).domain().sum(|i| i);
    /// assert!(equiv(&s, &Term::lit(6)).holds());
    /// ```
    fn sum<R: Operand>(&self, body: impl Fn(Self::Elem) -> R) -> Term<R::Sort> {
        let zero = || Term::<R::Sort>::from_ast(R::Sort::from_i64(0));
        let terms = guarded(
            self.candidates(),
            |e| body(e).operand(),
            |c, t| c.ite(t, zero()),
        );
        let mut asts = terms.iter().map(|t| t.ast().clone());
        match asts.next() {
            Some(x) => Term::from_ast(asts.fold(x, |acc, t| R::Sort::add(&acc, &t))),
            None => zero(),
        }
    }

    /// ⋀_{i<j} (cᵢ ∧ cⱼ) → f(xᵢ) ≠ f(xⱼ)
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// let p = (0..2).domain().all_different(|i| x.clone() + i);
    /// assert!(valid(&Prop::from(true), &p).holds());
    /// ```
    fn all_different<S: Sort, R: IntoSym<Out = Term<S>>>(
        &self,
        body: impl Fn(Self::Elem) -> R,
    ) -> Prop {
        let items: Vec<(Term<S>, Option<Prop>)> = self
            .candidates()
            .into_iter()
            .map(|(e, cond)| (body(e).into_sym(), cond))
            .collect();
        if items.iter().all(|(_, cond)| cond.is_none()) {
            let asts: Vec<&S::Ast> = items.iter().map(|(t, _)| t.ast()).collect();
            return Prop::from_ast(<S::Ast as Ast>::distinct(&asts));
        }
        let mut props = Vec::new();
        for (i, (ti, ci)) in items.iter().enumerate() {
            for (tj, cj) in &items[i + 1..] {
                let both = Prop::all(ci.iter().chain(cj).cloned());
                props.push(both.implies(ti.ne(tj)));
            }
        }
        Prop::all(props)
    }

    /// {x ∈ s | p(x)}, symbolic
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// let s = (1..=3).domain().select(|i| x.ge(i));
    /// assert!(valid(&x.eq(2), &s.len().eq(2)).holds());
    /// ```
    fn select<R: Into<Prop>>(&self, pred: impl Fn(Self::Elem) -> R) -> Set<Self::Elem>
    where
        Self::Elem: Shape + Ord,
    {
        let (keys, hits): (Vec<_>, Vec<_>) = self
            .candidates()
            .into_iter()
            .map(|(e, cond)| {
                let hit = pred(e.clone()).into();
                let hit = match cond {
                    Some(cond) => cond & hit,
                    None => hit,
                };
                (e, Term::from_ast(hit.ast().clone()))
            })
            .unzip();
        Set::from_parts(keys, hits)
    }
}

impl<C: Candidates + ?Sized> Quantify for C {}

/// Σₓ [c(x) ∧ body(x)] ⋈ n, where ⋈ is =, ≥ or ≤ by `make`
///
/// ```text
/// pb(1..=3, body, pb_eq, 1) = PbEq([body(1), body(2), body(3)], 1)
/// ```
/// ## Panics
/// If `n > i32::MAX`.
fn pb<C: Candidates + ?Sized, R: Into<Prop>>(
    domain: &C,
    body: impl Fn(C::Elem) -> R,
    make: impl Fn(&[(&Bool, i32)], i32) -> Bool,
    n: usize,
) -> Prop {
    let props = guarded(domain.candidates(), |e| body(e).into(), |c, p| c.and(p));
    let lits: Vec<(&Bool, i32)> = props.iter().map(|p| (p.ast(), 1)).collect();
    let k = i32::try_from(n).expect("The number of items exceeds the i32 limit");
    Prop::from_ast(make(&lits, k))
}
