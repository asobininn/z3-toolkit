use crate::{
    Prop,
    solver::{Failure, Model, Solver},
    term::Symbolic,
};

/// P ⊨ G, or why not
///
/// The result of [`valid`] and [`equiv`].
///
/// [`valid`] と [`equiv`] の結果。
#[derive(Debug)]
pub enum Check {
    /// P ⊨ G
    Holds,
    /// m ⊨ R ∧ P ∧ ¬G, where R is the range
    Counterexample(Model),
    /// Z3 gave up, with its reason.
    Unknown(String),
}

impl Check {
    /// P ⊨ G
    pub fn holds(&self) -> bool {
        matches!(self, Check::Holds)
    }
}

/// P ⊨ G ⇔ R ∧ P ∧ ¬G is unsat, where R is the ranges
///
/// The ranges of the variables are part of the premise.
///
/// 変数の範囲も前提に含まれる。
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = (1..=3).domain().fresh("x");
/// assert!(valid(&x.ne(1), &x.ge(2)).holds());
/// ```
pub fn valid(premise: &Prop, goal: &Prop) -> Check {
    let mut solver = Solver::new();
    // ¬∀x. φ(x) ≡ ∃x. ¬φ(x)
    solver.add(Prop::from_ast(premise.ast().clone()));
    solver.add(!goal.clone());
    match solver.solve() {
        Ok(model) => Check::Counterexample(model),
        Err(Failure::Unsat(_)) => Check::Holds,
        Err(err) => Check::Unknown(err.to_string()),
    }
}

/// ⊨ lhs = rhs
///
/// ## Examples
/// ```
/// # use z3_toolkit::prelude::*;
/// let x = Int.domain().fresh("x");
/// assert!(equiv(&(x.clone() + x.clone()), &(x * 2)).holds());
/// ```
pub fn equiv<S: Symbolic>(lhs: &S, rhs: &S) -> Check {
    // equiv(l, r) ≡ valid(T, l = r)
    valid(&Prop::from(true), &lhs.sym_eq(rhs))
}
