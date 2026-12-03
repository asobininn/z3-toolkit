use crate::{
    Prop,
    solver::{Failure, Model, Solver},
    term::Symbolic,
};

#[derive(Debug)]
pub enum Check {
    /// The goal follow from the premise: P ⊨ G
    Holds,
    /// A counterexample m ⊨ R ∧ P ∧ ¬G
    Counterexample(Model),
    Unknown(String),
}

impl Check {
    pub fn holds(&self) -> bool {
        matches!(self, Check::Holds)
    }
}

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

pub fn equiv<S: Symbolic>(lhs: &S, rhs: &S) -> Check {
    // equiv(l, r) ≡ valid(T, l = r)
    valid(&Prop::from(true), &lhs.sym_eq(rhs))
}
