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

pub trait Assertion {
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

/// Collects each variable's range once, on first appearance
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

pub struct Solver<B: Backend = z3::Solver> {
    inner: B,
    ranges: Ranges,
    labels: label::Labels,
}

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

    pub fn solve_all(self) -> SolveAll {
        SolveAll {
            solver: self,
            over: None,
            done: false,
        }
    }

    pub fn to_smt2(&self) -> String {
        self.inner.to_smt2()
    }
}

impl Optimizer {
    pub fn minimize<T: Arith>(&mut self, objective: &Term<T>) {
        self.background(objective.ast());
        self.inner.minimize(objective.ast());
    }

    pub fn maximize<T: Arith>(&mut self, objective: &Term<T>) {
        self.background(objective.ast());
        self.inner.maximize(objective.ast());
    }
}

impl<B: Backend> Solver<B> {
    fn with_backend() -> Self {
        Self {
            inner: B::create(),
            ranges: Ranges::default(),
            labels: label::Labels::default(),
        }
    }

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

    fn background(&mut self, ast: &impl z3::ast::Ast) {
        for range in self.ranges.of(ast) {
            self.inner.assert(&range);
        }
    }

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

pub struct SolveAll {
    solver: Solver,
    over: Option<Vec<Dynamic>>,
    done: bool,
}

impl SolveAll {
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
