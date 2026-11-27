use crate::{
    Prop,
    solver::{Failure, Model, Solver},
};

#[derive(Debug)]
pub enum Check {
    Holds,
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
        Err(Failure::Unsat) => Check::Holds,
        Err(err) => Check::Unknown(err.to_string()),
    }
}
