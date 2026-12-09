mod backend;
mod check;
mod failure;
mod label;
mod model;

use std::collections::HashSet;

use z3::ast::{Bool, Dynamic};

#[doc(hidden)]
pub use backend::Backend;
pub use check::{Check, equiv, valid};
pub use failure::Failure;
pub use label::{Core, Label, Tag};
pub use model::{Model, differs};

use crate::{Arith, Prop, Symbolic, Term, term::registry};

/// `Prop`, `&Prop`, `Term<bool>`, `bool`
///
/// What a solver accepts.
///
/// ソルバが受け取れるもの。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let mut s = Solver::new();
/// s.add(true);
/// assert!(s.solve().is_ok());
/// ```
pub trait Assertion {
    /// (φ, label)
    fn into_assertion(self) -> (Bool, Option<Tag>);
}

impl Assertion for Prop {
    fn into_assertion(self) -> (Bool, Option<Tag>) {
        (self.ast().clone(), self.label_tag().cloned())
    }
}
impl Assertion for &Prop {
    fn into_assertion(self) -> (Bool, Option<Tag>) {
        self.clone().into_assertion()
    }
}
impl Assertion for Term<bool> {
    fn into_assertion(self) -> (Bool, Option<Tag>) {
        (self.ast().clone(), None)
    }
}
impl Assertion for bool {
    fn into_assertion(self) -> (Bool, Option<Tag>) {
        (Bool::from_bool(self), None)
    }
}
impl Assertion for Bool {
    fn into_assertion(self) -> (Bool, Option<Tag>) {
        (self, None)
    }
}

/// close(S) = ranges of S, and transitively of the variables in them
///
/// Collects each variable's range once, on first appearance.
///
/// 各変数の範囲を、初めて現れたときに1回だけ集める。
///
/// ```text
/// of(x + y) = [1 ≤ x ≤ 3, 0 ≤ y],  then of(x) = []
/// ```
#[derive(Default)]
pub(crate) struct Ranges {
    vars: HashSet<Dynamic>,
}
impl Ranges {
    pub(crate) fn of(&mut self, ast: &impl z3::ast::Ast) -> Vec<Bool> {
        self.close(registry::consts(ast))
    }
    pub(crate) fn close(&mut self, seeds: Vec<Dynamic>) -> Vec<Bool> {
        let mut out = Vec::new();
        let mut work = seeds;
        while let Some(var) = work.pop() {
            if !self.vars.insert(var.clone()) {
                continue;
            }
            if let Some(range) = registry::membership(&var)
                && range.as_bool() != Some(true)
            {
                work.extend(registry::consts(&range));
                out.push(range);
            }
        }
        out
    }
}

/// A solver that adds each variable's range automatically.
///
/// 変数の範囲を自動で加えるソルバ。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = (1..=3).domain().fresh("x");
/// let mut s = Solver::new();
/// s.add(x.gt(2));
/// assert_eq!(s.solve()?.get(&x)?, 3);
/// # Ok::<_, Box<dyn std::error::Error>>(())
/// ```
pub struct Solver<B: Backend = z3::Solver> {
    inner: B,
    ranges: Ranges,
    labels: label::Labels,
}

/// `Solver<z3::Optimize>`
///
/// A solver with objectives; made by [`Solver::optimizer`].
///
/// 目的関数を持つソルバ。[`Solver::optimizer`] から作る。
pub type Optimizer = Solver<z3::Optimize>;

impl Default for Solver {
    fn default() -> Self {
        Self::new()
    }
}

impl Solver {
    pub fn new() -> Self {
        Self::with_backend()
    }

    pub fn optimizer() -> Optimizer {
        Optimizer::with_backend()
    }

    /// m₁, m₂, ... with mᵢ₊₁ ⊨ differs(m₁) ∧ ... ∧ differs(mᵢ)
    ///
    /// All models, over every variable seen so far.
    ///
    /// これまでに現れた全ての変数について、全てのモデル。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = (1..=3).domain().fresh("x");
    /// let mut s = Solver::new();
    /// s.add(x.ne(2));
    /// assert_eq!(s.solve_all().count(), 2);
    /// ```
    pub fn solve_all(self) -> SolveAll {
        SolveAll {
            solver: self,
            over: None,
            done: false,
        }
    }

    /// The assertions in SMT-LIB 2.
    ///
    /// SMT-LIB 2 形式の制約。
    pub fn to_smt2(&self) -> String {
        self.inner.to_smt2()
    }
}

impl Optimizer {
    /// min f
    ///
    /// The ranges of the objective's variables are added too.
    ///
    /// 目的関数の変数の範囲も加える。
    pub fn minimize<T: Arith>(&mut self, objective: &Term<T>) {
        self.background(objective.ast());
        self.inner.minimize(objective.ast());
    }

    /// max f
    ///
    /// The ranges of the objective's variables are added too.
    ///
    /// 目的関数の変数の範囲も加える。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = (1..=3).domain().fresh("x");
    /// let mut s = Solver::optimizer();
    /// s.maximize(&x);
    /// assert_eq!(s.solve()?.get(&x)?, 3);
    /// # Ok::<_, Box<dyn std::error::Error>>(())
    /// ```
    pub fn maximize<T: Arith>(&mut self, objective: &Term<T>) {
        self.background(objective.ast());
        self.inner.maximize(objective.ast());
    }
}

impl<B: Backend> Solver<B> {
    /// Hands over the raw `z3::Solver` or `z3::Optimize`, for features this crate doesn't wrap. ✅
    ///
    /// ラップしていない機能のために、生の `z3::Solver` か `z3::Optimize` を渡す。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = (1..=3).domain().fresh("x");
    /// let mut s = Solver::optimizer();
    /// s.add(x.ne(3));
    /// let raw = s.into_inner();
    /// raw.assert_soft(x.eq(3).ast(), 1, None); // MaxSAT
    /// raw.assert_soft(x.eq(2).ast(), 1, None);
    /// raw.check(&[]);
    /// let m = Model::new(raw.get_model().unwrap());
    /// assert_eq!(m.get(&x)?, 2);
    /// # Ok::<_, Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// Ranges and labels added so far stay in effect. Variables first mentioned afterwards get
    /// no range, so bring them in with [`add`](Self::add) before handing over.
    ///
    /// それまでに加えた範囲とラベルはそのまま効く。渡した後に初めて書いた変数には範囲が付かない
    /// ので、渡す前に [`add`](Self::add) で持ち込んでおく。
    pub fn into_inner(self) -> B {
        self.inner
    }

    fn with_backend() -> Self {
        Self {
            inner: B::create(),
            ranges: Ranges::default(),
            labels: label::Labels::default(),
        }
    }

    /// φ ∧ ranges(φ)
    ///
    /// A labeled `Prop` is tracked for the unsat core.
    ///
    /// ラベル付きの `Prop` は unsat core のために追跡する。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let x = Int.domain().fresh("x");
    /// let mut s = Solver::new();
    /// s.add(x.gt(3).label("big"));
    /// s.add(x.lt(2).label("small"));
    /// let Err(Failure::Unsat(core)) = s.solve() else { panic!() };
    /// assert_eq!(core.of::<&str>().len(), 2);
    /// ```
    pub fn add(&mut self, assertion: impl Assertion) {
        let (ast, tag) = assertion.into_assertion();
        self.background(&ast);
        match tag {
            Some(tag) => {
                let tracker = self.labels.tracker(tag);
                self.inner.assert_and_track(&ast, &tracker);
            }
            None => self.inner.assert(&ast),
        }
    }

    /// Asserts the ranges of the variables in `ast` not yet seen.
    ///
    /// `ast` の中のまだ見ていない変数の範囲を加える。
    ///
    /// ```text
    /// background(x < y) ⇒ assert(1 ≤ x ≤ 3), assert(1 ≤ y ≤ 3)
    /// ```
    fn background(&mut self, ast: &impl z3::ast::Ast) {
        for range in self.ranges.of(ast) {
            self.inner.assert(&range);
        }
    }

    /// m ⊨ φ
    ///
    /// ## Errors
    /// [`Failure::Unsat`] with the labels in the core, or [`Failure::Unknown`].
    ///
    /// core の中のラベル付きの [`Failure::Unsat`]、または [`Failure::Unknown`]。
    pub fn solve(&mut self) -> Result<Model, Failure> {
        use z3::SatResult::*;
        match self.inner.check() {
            Sat => {
                let model = self
                    .inner
                    .model()
                    .ok_or_else(|| Failure::Unknown("There is no model".into()))?;
                Ok(Model::new(model))
            }
            Unsat => Err(Failure::Unsat(self.labels.core(&self.inner.unsat_core()))),
            Unknown => Err(Failure::Unknown(
                self.inner.reason_unknown().unwrap_or_default(),
            )),
        }
    }
}

/// The iterator of [`Solver::solve_all`].
///
/// [`Solver::solve_all`] のイテレータ。
pub struct SolveAll {
    solver: Solver,
    over: Option<Vec<Dynamic>>,
    done: bool,
}

impl SolveAll {
    /// Models that differ only in `value`
    ///
    /// Enumerates over the atoms of `value` instead of every variable.
    ///
    /// 全ての変数の代わりに `value` の原子だけで列挙する。
    ///
    /// ## Examples
    /// ```
    /// # use z3_toolkit::prelude::*;
    /// let [x, y] = (1..=3).domain().power::<2>().fresh("x y");
    /// let mut s = Solver::new();
    /// s.add(x.lt(y.clone()));
    /// assert_eq!(s.solve_all().over(&x).count(), 2);
    /// ```
    pub fn over<S: Symbolic>(mut self, value: &S) -> SolveAll {
        let mut atoms = Vec::new();
        value.atoms(&mut atoms);
        self.over = Some(atoms.clone());
        let seeds = atoms.iter().flat_map(registry::consts).collect();
        for range in self.solver.ranges.close(seeds) {
            self.solver.inner.assert(&range);
        }
        self
    }
}

/// Stops at unsat, or after yielding an error.
///
/// unsat で止まる。エラーを返した後も止まる。
impl Iterator for SolveAll {
    type Item = Result<Model, Failure>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        match self.solver.solve() {
            Ok(model) => {
                let atoms = match &self.over {
                    Some(atoms) => atoms.clone(),
                    None => self.solver.ranges.vars.iter().cloned().collect(),
                };
                let block = differs(&model, &DynAtoms(atoms));
                self.solver.inner.assert(block.ast());
                Some(Ok(model))
            }
            Err(Failure::Unsat(_)) => {
                self.done = true;
                None
            }
            Err(err) => {
                self.done = true;
                Some(Err(err))
            }
        }
    }
}

/// Raw atoms as a [`Symbolic`], for [`differs`].
///
/// [`differs`] に渡すための、生の原子の [`Symbolic`]。
#[derive(Clone)]
struct DynAtoms(Vec<Dynamic>);

impl Symbolic for DynAtoms {
    type Value = ();

    fn ite(_: &Bool, on_true: &Self, _: &Self) -> Self {
        on_true.clone()
    }
    fn sym_eq(&self, _: &Self) -> Prop {
        unreachable!()
    }
    fn read(&self, _: &z3::Model) -> Result<Self::Value, crate::TermError> {
        Ok(())
    }
    fn atoms(&self, out: &mut Vec<Dynamic>) {
        out.extend(self.0.iter().cloned());
    }
}
