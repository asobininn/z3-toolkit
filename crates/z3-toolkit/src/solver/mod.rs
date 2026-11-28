mod check;
mod failure;
mod model;

use std::collections::HashSet;

pub use check::{Check, equiv, valid};
pub use failure::Failure;
pub use model::{Model, differs};
use z3::ast::{Bool, Dynamic};

use crate::{Prop, Term, term::registry};

pub trait Assertion {
    fn assert_into(self, solver: &mut Solver);
}

impl Assertion for Prop {
    fn assert_into(self, solver: &mut Solver) {
        solver.add_bool(self.ast().clone());
    }
}
impl Assertion for &Prop {
    fn assert_into(self, solver: &mut Solver) {
        self.clone().assert_into(solver);
    }
}
impl Assertion for Term<bool> {
    fn assert_into(self, solver: &mut Solver) {
        solver.add_bool(self.ast().clone());
    }
}
impl Assertion for bool {
    fn assert_into(self, solver: &mut Solver) {
        solver.add_bool(Bool::from_bool(self));
    }
}

pub struct Solver {
    inner: z3::Solver,
    vars: HashSet<Dynamic>,
}

impl Default for Solver {
    fn default() -> Self {
        Self::new()
    }
}

impl Solver {
    pub fn new() -> Self {
        Self {
            inner: z3::Solver::new(),
            vars: HashSet::new(),
        }
    }

    pub fn add(&mut self, assertion: impl Assertion) {
        assertion.assert_into(self);
    }

    fn add_bool(&mut self, ast: Bool) {
        for range in self.background(&ast) {
            self.inner.assert(&range);
        }
        self.inner.assert(&ast);
    }

    fn background(&mut self, ast: &Bool) -> Vec<Bool> {
        let mut out = Vec::new();
        let mut stack = vec![ast.clone()];
        while let Some(node) = stack.pop() {
            for var in registry::consts(&node) {
                let range = registry::membership(&var);
                if !self.vars.insert(var) {
                    continue;
                }
                if let Some(range) = range
                    && range.as_bool() != Some(true)
                {
                    stack.push(range.clone());
                    out.push(range);
                }
            }
        }
        out
    }

    pub fn solve(&mut self) -> Result<Model, Failure> {
        use z3::SatResult::*;
        match self.inner.check() {
            Sat => {
                let model = self
                    .inner
                    .get_model()
                    .ok_or_else(|| Failure::Unknown("There is no model".into()))?;
                Ok(Model::new(model))
            }
            Unsat => Err(Failure::Unsat),
            Unknown => Err(Failure::Unknown(
                self.inner.get_reason_unknown().unwrap_or_default(),
            )),
        }
    }
}
